package bot.nako.launcher

import kotlin.random.Random

class Scenes(private var previous: String?, private val random: Random = Random.Default) {
    private var current: String? = null

    fun start(): String {
        current?.let { return it }
        val next = listOf("vinyl", "arcade", "cat", "fireflies", "handheld").filterNot { it == previous }.random(random)
        previous = next
        current = next
        return next
    }

    fun stop() {
        current = null
    }
}
