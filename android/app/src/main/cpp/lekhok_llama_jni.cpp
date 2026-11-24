#include <jni.h>
#include <android/log.h>

#include <algorithm>
#include <chrono>
#include <mutex>
#include <string>
#include <vector>

#include "llama.h"

#define LOG_TAG "LekhokLlama"
#define LOGI(...) __android_log_print(ANDROID_LOG_INFO, LOG_TAG, __VA_ARGS__)
#define LOGW(...) __android_log_print(ANDROID_LOG_WARN, LOG_TAG, __VA_ARGS__)

namespace {

struct Session {
    llama_model * model = nullptr;
    llama_context * ctx = nullptr;
    const llama_vocab * vocab = nullptr;
};

std::once_flag g_backend_once;

std::string to_string(JNIEnv * env, jstring value) {
    if (value == nullptr) return {};
    const char * chars = env->GetStringUTFChars(value, nullptr);
    std::string out(chars != nullptr ? chars : "");
    if (chars != nullptr) env->ReleaseStringUTFChars(value, chars);
    return out;
}

std::string token_to_text(const llama_vocab * vocab, llama_token token) {
    char buffer[256];
    int32_t count = llama_token_to_piece(vocab, token, buffer, sizeof(buffer), 0, false);
    if (count >= 0) return std::string(buffer, count);
    std::vector<char> big(static_cast<size_t>(-count) + 1);
    count = llama_token_to_piece(vocab, token, big.data(), static_cast<int32_t>(big.size()), 0, false);
    if (count <= 0) return {};
    return std::string(big.data(), count);
}

}  // namespace

extern "C" JNIEXPORT jlong JNICALL
Java_com_lekhok_keyboard_LlamaBridge_nativeLoad(
        JNIEnv * env, jobject /* thiz */, jstring path, jint context_size, jint threads) {
    const std::string model_path = to_string(env, path);
    if (model_path.empty()) return 0;

    std::call_once(g_backend_once, [] { llama_backend_init(); });

    llama_model_params model_params = llama_model_default_params();
    model_params.n_gpu_layers = 0;  // CPU only; the IME has no GPU permission path.

    const auto load_start = std::chrono::steady_clock::now();
    llama_model * model = llama_model_load_from_file(model_path.c_str(), model_params);
    if (model == nullptr) {
        LOGW("model load failed");
        return 0;
    }

    llama_context_params context_params = llama_context_default_params();
    context_params.n_ctx = static_cast<uint32_t>(std::max(512, static_cast<int>(context_size)));
    context_params.n_batch = 512;
    context_params.n_threads = std::max(1, std::min(static_cast<int>(threads), 8));
    context_params.n_threads_batch = context_params.n_threads;

    llama_context * ctx = llama_init_from_model(model, context_params);
    if (ctx == nullptr) {
        llama_model_free(model);
        LOGW("context creation failed");
        return 0;
    }

    const auto load_ms = std::chrono::duration_cast<std::chrono::milliseconds>(
        std::chrono::steady_clock::now() - load_start).count();
    LOGI("model loaded in %lld ms", static_cast<long long>(load_ms));

    auto * session = new Session();
    session->model = model;
    session->ctx = ctx;
    session->vocab = llama_model_get_vocab(model);
    return reinterpret_cast<jlong>(session);
}

extern "C" JNIEXPORT jstring JNICALL
Java_com_lekhok_keyboard_LlamaBridge_nativeGenerate(
        JNIEnv * env, jobject /* thiz */, jlong handle, jstring prompt, jint max_tokens) {
    auto * session = reinterpret_cast<Session *>(handle);
    if (session == nullptr || session->ctx == nullptr || session->vocab == nullptr) {
        return env->NewStringUTF("");
    }

    const std::string text = to_string(env, prompt);
    if (text.empty()) return env->NewStringUTF("");

    // Tokenize with special tokens so ChatML markers are recognized.
    std::vector<llama_token> tokens;
    int32_t needed = llama_tokenize(
        session->vocab, text.data(), static_cast<int32_t>(text.size()),
        nullptr, 0, true, true);
    if (needed == 0) return env->NewStringUTF("");
    if (needed < 0) needed = -needed;
    tokens.resize(static_cast<size_t>(needed));
    const int32_t count = llama_tokenize(
        session->vocab, text.data(), static_cast<int32_t>(text.size()),
        tokens.data(), static_cast<int32_t>(tokens.size()), true, true);
    if (count <= 0) return env->NewStringUTF("");
    tokens.resize(static_cast<size_t>(count));

    const int batch_size = 512;
    const auto start = std::chrono::steady_clock::now();
    for (size_t offset = 0; offset < tokens.size(); offset += batch_size) {
        const int32_t chunk = static_cast<int32_t>(
            std::min<size_t>(batch_size, tokens.size() - offset));
        llama_batch batch = llama_batch_get_one(tokens.data() + offset, chunk);
        if (llama_decode(session->ctx, batch) != 0) {
            LOGW("prompt decode failed at offset %zu", offset);
            return env->NewStringUTF("");
        }
    }
    const auto prompt_ms = std::chrono::duration_cast<std::chrono::milliseconds>(
        std::chrono::steady_clock::now() - start).count();

    llama_sampler_chain_params sampler_params = llama_sampler_chain_default_params();
    llama_sampler * sampler = llama_sampler_chain_init(sampler_params);
    llama_sampler_chain_add(sampler, llama_sampler_init_greedy());

    std::string output;
    int generated = 0;
    const int limit = std::max(1, std::min(static_cast<int>(max_tokens), 256));
    for (int i = 0; i < limit; ++i) {
        const llama_token token = llama_sampler_sample(sampler, session->ctx, -1);
        if (token == LLAMA_TOKEN_NULL || llama_vocab_is_eog(session->vocab, token)) break;
        output += token_to_text(session->vocab, token);
        ++generated;
        llama_batch batch = llama_batch_get_one(const_cast<llama_token *>(&token), 1);
        if (llama_decode(session->ctx, batch) != 0) break;
    }

    llama_sampler_free(sampler);
    const auto total_ms = std::chrono::duration_cast<std::chrono::milliseconds>(
        std::chrono::steady_clock::now() - start).count();
    LOGI("generated %d tokens; prompt %lld ms; total %lld ms",
         generated, static_cast<long long>(prompt_ms), static_cast<long long>(total_ms));

    return env->NewStringUTF(output.c_str());
}

extern "C" JNIEXPORT void JNICALL
Java_com_lekhok_keyboard_LlamaBridge_nativeFree(
        JNIEnv * /* env */, jobject /* thiz */, jlong handle) {
    auto * session = reinterpret_cast<Session *>(handle);
    if (session == nullptr) return;
    if (session->ctx != nullptr) llama_free(session->ctx);
    if (session->model != nullptr) llama_model_free(session->model);
    delete session;
}
