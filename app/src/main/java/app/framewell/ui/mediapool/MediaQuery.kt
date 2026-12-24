package app.framewell.ui.mediapool

import androidx.annotation.StringRes
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import app.framewell.R
import app.framewell.model.Bin
import app.framewell.model.Media

enum class MediaSort(@StringRes val labelRes: Int, val comparator: Comparator<Media>) {
    Name(R.string.media_sort_name, compareBy<Media> { it.name.lowercase() }),
    Duration(R.string.media_sort_duration, compareBy<Media> { it.durationUs }),
    Recent(R.string.media_sort_recent, compareByDescending<Media> { it.modifiedMs }),
}

enum class MediaLayout { Tiles, List }

class MediaFilter {
    var query by mutableStateOf("")
    var sort by mutableStateOf(MediaSort.Name)
    var layout by mutableStateOf(MediaLayout.Tiles)
    var binId by mutableStateOf<String?>(null)
}

object MediaQuery {
    private const val KIND_PREFIX = "kind:"
    private val whitespace = Regex("\\s+")

    fun visible(media: List<Media>, bin: Bin?, query: String, sort: MediaSort): List<Media> =
        media
            .filter { item -> bin == null || inBin(item, bin) }
            .filter { item -> matches(item, query) }
            .sortedWith(sort.comparator)

    private fun inBin(item: Media, bin: Bin): Boolean {
        val smartQuery = bin.smartQuery
        return if (smartQuery != null) matches(item, smartQuery) else item.binId == bin.id
    }

    private fun matches(item: Media, query: String): Boolean =
        query.lowercase().split(whitespace).filter { it.isNotEmpty() }.all { term -> termMatches(item, term) }

    private fun termMatches(item: Media, term: String): Boolean {
        if (term.startsWith(KIND_PREFIX)) return item.kind.name == term.removePrefix(KIND_PREFIX)
        return item.name.lowercase().contains(term) || item.keywords.any { keyword -> keyword.lowercase().contains(term) }
    }
}
