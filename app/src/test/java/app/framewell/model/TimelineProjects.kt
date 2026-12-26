package app.framewell.model

fun timelineProject(tracks: List<Track>, markers: List<Marker> = emptyList()): Project =
    Project(sequences = listOf(Sequence(tracks = tracks, markers = markers)))
