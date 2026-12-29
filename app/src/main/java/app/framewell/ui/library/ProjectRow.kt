package app.framewell.ui.library

import android.text.format.DateUtils
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Movie
import androidx.compose.material3.Card
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.library.ProjectSummary
import app.framewell.ui.portable.ArchiveMenu

@Composable
fun ProjectRow(project: ProjectSummary, onClick: () -> Unit, onExport: () -> Unit, modifier: Modifier = Modifier) {
    val context = LocalContext.current
    val modified = DateUtils.formatDateTime(
        context,
        project.modifiedMs,
        DateUtils.FORMAT_SHOW_DATE or DateUtils.FORMAT_SHOW_TIME or DateUtils.FORMAT_ABBREV_ALL,
    )
    Card(onClick = onClick, modifier = modifier.fillMaxWidth()) {
        Row(
            modifier = Modifier.heightIn(min = 64.dp).padding(16.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(Icons.Filled.Movie, contentDescription = null)
            Column(Modifier.padding(start = 16.dp).weight(1f)) {
                Text(project.name, style = MaterialTheme.typography.titleMedium)
                Text(
                    stringResource(R.string.project_modified, modified),
                    style = MaterialTheme.typography.bodySmall,
                )
            }
            ArchiveMenu(
                name = R.string.project_more_name,
                detail = R.string.project_more_detail,
                label = R.string.project_export_archive,
                onSelect = onExport,
            )
        }
    }
}
