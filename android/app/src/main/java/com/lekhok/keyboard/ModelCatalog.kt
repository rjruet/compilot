package com.lekhok.keyboard

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject

data class CatalogPromptFormat(
    val template: String,
    val stopTokens: List<String>,
)

data class CatalogModel(
    val id: String,
    val name: String,
    val family: String,
    val promptFormat: String,
    val license: String,
    val licenseUrl: String,
    val parameters: String,
    val quantization: String,
    val quantizedMb: Int,
    val minRamMb: Int,
    val languages: List<String>,
    val capabilities: List<String>,
    val notes: String,
    val url: String,
    val bytes: Long,
    val sha256: String,
)

data class LocalModelCatalogData(
    val schema: Int,
    val version: String,
    val systemPrompt: String,
    val promptFormats: Map<String, CatalogPromptFormat>,
    val models: List<CatalogModel>,
)

/**
 * Canonical local-model catalog shared with desktop and future shells.
 *
 * The JSON asset is copied from `core/catalog/local-models.json` by Gradle and
 * carries metadata only. Android never downloads inside the keyboard process:
 * it uses the same source URLs/IDs/hashes for external browser downloads and
 * verified local imports.
 */
object ModelCatalog {
    @Volatile
    private var cached: LocalModelCatalogData? = null

    fun load(context: Context): LocalModelCatalogData {
        cached?.let { return it }
        val text = context.assets.open("local-models.json")
            .bufferedReader(Charsets.UTF_8)
            .use { it.readText() }
        val data = parse(text) ?: error("the shared local-model catalog is invalid")
        cached = data
        return data
    }

    fun parse(text: String): LocalModelCatalogData? {
        return try {
            val root = JSONObject(text)
            if (root.optInt("schema", -1) != 1) return null
            val version = root.optString("version").trim()
            val systemPrompt = root.optString("systemPrompt").trim()
            if (version.isEmpty() || systemPrompt.isEmpty()) return null
            val formatsJson = root.optJSONObject("promptFormats") ?: return null
            val formats = linkedMapOf<String, CatalogPromptFormat>()
            val keys = formatsJson.keys()
            while (keys.hasNext()) {
                val key = keys.next()
                val item = formatsJson.optJSONObject(key) ?: return null
                val template = item.optString("template")
                if (template.isEmpty()) return null
                val stopTokens = stringList(item.optJSONArray("stopTokens")) ?: return null
                if (stopTokens.isEmpty()) return null
                formats[key] = CatalogPromptFormat(template, stopTokens)
            }
            val modelsJson = root.optJSONArray("models") ?: return null
            val models = mutableListOf<CatalogModel>()
            for (index in 0 until modelsJson.length()) {
                val item = modelsJson.optJSONObject(index) ?: return null
                val id = item.optString("id").trim()
                val name = item.optString("name").trim()
                val promptFormat = item.optString("promptFormat").trim()
                val url = item.optString("url").trim()
                val sha256 = item.optString("sha256").trim().lowercase()
                val bytes = item.optLong("bytes", -1)
                val minRamMb = item.optInt("minRamMb", -1)
                val quantizedMb = item.optInt("quantizedMb", -1)
                val languages = stringList(item.optJSONArray("languages")) ?: return null
                val capabilities = stringList(item.optJSONArray("capabilities")) ?: return null
                if (id.isEmpty() || name.isEmpty() || !formats.containsKey(promptFormat)) return null
                if (!url.startsWith("https://")) return null
                if (!sha256.matches(Regex("[0-9a-f]{64}"))) return null
                if (bytes <= 0 || minRamMb <= 0 || quantizedMb <= 0 || languages.isEmpty()) return null
                models += CatalogModel(
                    id = id,
                    name = name,
                    family = item.optString("family").trim(),
                    promptFormat = promptFormat,
                    license = item.optString("license").trim(),
                    licenseUrl = item.optString("licenseUrl").trim(),
                    parameters = item.optString("parameters").trim(),
                    quantization = item.optString("quantization").trim(),
                    quantizedMb = quantizedMb,
                    minRamMb = minRamMb,
                    languages = languages,
                    capabilities = capabilities,
                    notes = item.optString("notes").trim(),
                    url = url,
                    bytes = bytes,
                    sha256 = sha256,
                )
            }
            if (models.isEmpty()) return null
            LocalModelCatalogData(
                schema = 1,
                version = version,
                systemPrompt = systemPrompt,
                promptFormats = formats,
                models = models,
            )
        } catch (_: Exception) {
            null
        }
    }

    /** Test-only helper; production loads the shared asset through [load]. */
    fun seedForTests(text: String) {
        cached = parse(text) ?: error("invalid test catalog")
    }

    fun currentOrNull(): LocalModelCatalogData? {
        cached?.let { return it }
        val stream = Thread.currentThread().contextClassLoader
            ?.getResourceAsStream("local-models.json")
            ?: return null
        val text = stream.bufferedReader(Charsets.UTF_8).use { it.readText() }
        val data = parse(text) ?: return null
        cached = data
        return data
    }

    fun knownPromptFormats(): Set<String> =
        currentOrNull()?.promptFormats?.keys ?: setOf("chatml", "llama3", "gemma3")

    fun resolvePromptFormat(modelId: String, requested: String): String? {
        val explicit = requested.trim().lowercase()
        if (explicit.isNotEmpty()) {
            return if (knownPromptFormats().contains(explicit)) explicit else null
        }
        val data = currentOrNull()
        data?.models?.firstOrNull { it.id.equals(modelId.trim(), ignoreCase = true) }
            ?.let { return it.promptFormat }
        val lower = modelId.trim().lowercase()
        return when {
            lower.contains("gemma-3") || lower.contains("gemma3") -> "gemma3"
            lower.contains("llama-3.2") || lower.contains("llama3.2") ||
                lower.contains("llama-3") -> "llama3"
            else -> if (knownPromptFormats().contains("chatml")) "chatml" else null
        }
    }

    fun formatFor(modelId: String, requested: String): CatalogPromptFormat? {
        val key = resolvePromptFormat(modelId, requested) ?: return null
        return currentOrNull()?.promptFormats?.get(key)
            ?: knownFallbackFormat(key)
    }

    private fun knownFallbackFormat(key: String): CatalogPromptFormat? {
        // Only used if a unit test calls PromptBuilder without loading the asset.
        return currentOrNull()?.promptFormats?.get(key)
    }

    private fun stringList(array: JSONArray?): List<String>? {
        if (array == null) return null
        val out = mutableListOf<String>()
        for (index in 0 until array.length()) {
            val value = array.optString(index).trim()
            if (value.isEmpty()) return null
            out += value
        }
        return out
    }
}
