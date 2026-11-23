/* Linux IBus engine scaffold (Phase 6).
 *
 * The engine buffers Latin keys, asks the shared Rust core for Bengali, and
 * commits through IBus. Build with meson after a C ABI for the core exists.
 * This file is not compiled on Windows and is not a shipped shell.
 */

#include <ibus.h>

typedef struct _LekhokEngine {
    IBusEngine parent;
    GString *buffer;
} LekhokEngine;

typedef struct _LekhokEngineClass {
    IBusEngineClass parent;
} LekhokEngineClass;

G_DEFINE_TYPE(LekhokEngine, lekhok_engine, IBUS_TYPE_ENGINE)

/* Provided by the Rust core's C ABI. The caller owns the returned string and
 * releases it with lekhok_string_free. */
extern char *lekhok_transliterate(const char *latin);
extern void lekhok_string_free(char *value);

static void lekhok_engine_init(LekhokEngine *engine) {
    engine->buffer = g_string_new(NULL);
}

static void lekhok_engine_finalize(GObject *object) {
    LekhokEngine *engine = LEKHOK_ENGINE(object);
    g_string_free(engine->buffer, TRUE);
    G_OBJECT_CLASS(lekhok_engine_parent_class)->finalize(object);
}

static gboolean lekhok_engine_process_key_event(
    IBusEngine *base,
    guint keyval,
    guint keycode,
    guint state
) {
    LekhokEngine *engine = LEKHOK_ENGINE(base);
    (void)keycode;
    (void)state;

    if (keyval == IBUS_Escape) {
        g_string_truncate(engine->buffer, 0);
        return TRUE;
    }
    if (keyval == IBUS_BackSpace) {
        if (engine->buffer->len > 0) {
            g_string_truncate(engine->buffer, engine->buffer->len - 1);
            return TRUE;
        }
        return FALSE;
    }
    if (keyval == IBUS_space) {
        if (engine->buffer->len == 0) {
            return FALSE;
        }
        char *bengali = lekhok_transliterate(engine->buffer->str);
        if (bengali != NULL) {
            ibus_engine_commit_text(base, ibus_text_new_from_string(bengali));
            lekhok_string_free(bengali);
        }
        g_string_truncate(engine->buffer, 0);
        return TRUE;
    }
    if (keyval >= 'a' && keyval <= 'z') {
        g_string_append_c(engine->buffer, (gchar)keyval);
        return TRUE;
    }
    return FALSE;
}

static void lekhok_engine_class_init(LekhokEngineClass *klass) {
    GObjectClass *object_class = G_OBJECT_CLASS(klass);
    IBusEngineClass *engine_class = IBUS_ENGINE_CLASS(klass);
    object_class->finalize = lekhok_engine_finalize;
    engine_class->process_key_event = lekhok_engine_process_key_event;
}

static IBusEngine *lekhok_engine_new(IBusEngine *factory) {
    (void)factory;
    return IBUS_ENGINE(g_object_new(lekhok_engine_get_type(), NULL));
}

static void lekhok_factory_init(IBusFactory *factory) {
    ibus_factory_add_engine(factory, "lekhok", lekhok_engine_get_type());
}

int main(int argc, char **argv) {
    ibus_init();
    IBusBus *bus = ibus_bus_new();
    if (!ibus_bus_is_connected(bus)) {
        g_printerr("Lekhok: IBus daemon is not running\n");
        return 1;
    }
    GType factory_type = ibus_factory_get_type();
    IBusFactory *factory = IBUS_FACTORY(g_object_new(factory_type, NULL));
    lekhok_factory_init(factory);
    ibus_bus_request_name(bus, "org.freedesktop.IBus.Lekhok", 0);
    ibus_main();
    (void)argc;
    (void)argv;
    return 0;
}
