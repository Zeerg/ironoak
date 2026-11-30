@file:JvmName("IronoakDemo")

package io.ironoak.demo

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext as ioContext

/* Outer block comment /* nested block comment */ still commented */
sealed interface Result<out T> {
    data class Ok<T>(val value: T) : Result<T>
    data class Err(val message: String, val cause: Throwable? = null) : Result<Nothing>
}

enum class Mode { FAST, SAFE }

typealias Handler<T> = suspend (T) -> Result<String>

object Registry {
    private val items = mutableMapOf<String, Handler<String>>()

    fun register(name: String, handler: Handler<String>) {
        items[name] = handler
    }
}

class Client(private val baseUrl: String) {
    companion object {
        const val DEFAULT_TIMEOUT_MS = 5_000L
        val clazz = Client::class
    }

    suspend fun <T : Any> fetch(path: String, transform: (String) -> T): Result<T> =
        ioContext(Dispatchers.IO) {
            val url = "$baseUrl/$path"
            val payload = """
                {
                  "url": "$url",
                  "len": ${url.length},
                  "quoted": "${"inner"}"
                }
            """.trimIndent()
            when {
                path.isBlank() -> Result.Err("empty path")
                else -> Result.Ok(transform(payload))
            }
        }

    fun `handles backtick test identifiers cleanly`(): Char = '\u0041'
}
