package com.lekhok.keyboard

/**
 * Recommended open-source models for Bengali + English.
 *
 * The app never downloads a model: the keyboard process stays offline. Build
 * a `.lekhokmodel` pack from a GGUF file with `scripts/build-model-pack.ps1`
 * and import it. The catalog is guidance for which files to fetch and how much
 * RAM they need; a user-supplied pack is always allowed.
 */
data class CatalogModel(
    val id: String,
    val name: String,
    val license: String,
    val languages: List<String>,
    val parameters: String,
    val quantizedMb: Int,
    val minRamMb: Int,
    val notes: String,
)

object ModelCatalog {
    val models: List<CatalogModel> = listOf(
        CatalogModel(
            id = "qwen2.5-0.5b-instruct",
            name = "Qwen2.5 0.5B Instruct",
            license = "Apache-2.0",
            languages = listOf("English", "Bengali"),
            parameters = "0.5B",
            quantizedMb = 400,
            minRamMb = 2048,
            notes = "Fast multilingual floor. English and Bengali smoke-tested; Bengali quality is limited at 0.5B.",
        ),
        CatalogModel(
            id = "qwen2.5-1.5b-instruct",
            name = "Qwen2.5 1.5B Instruct",
            license = "Apache-2.0",
            languages = listOf("English", "Bengali"),
            parameters = "1.5B",
            quantizedMb = 1000,
            minRamMb = 4096,
            notes = "Better Bengali quality. Needs 4 GB+ and a larger download.",
        ),
        CatalogModel(
            id = "smollm2-360m-instruct",
            name = "SmolLM2 360M Instruct",
            license = "Apache-2.0",
            languages = listOf("English"),
            parameters = "360M",
            quantizedMb = 250,
            minRamMb = 1536,
            notes = "Fastest and smallest. English only; no Bengali claim.",
        ),
        CatalogModel(
            id = "gemma-3-270m-it",
            name = "Gemma 3 270M IT",
            license = "Gemma Terms (not OSI)",
            languages = listOf("English", "Bengali"),
            parameters = "270M",
            quantizedMb = 200,
            minRamMb = 1536,
            notes = "Small multilingual option. Review the Gemma Terms before shipping.",
        ),
    )
}
