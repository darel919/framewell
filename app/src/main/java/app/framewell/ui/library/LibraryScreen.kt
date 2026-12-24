package app.framewell.ui.library

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material3.ExtendedFloatingActionButton
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.library.ProjectSummary
import app.framewell.ui.controls.IconActionButton
import app.framewell.ui.portable.ArchiveMenu
import app.framewell.ui.portable.ArchiveProgressDialog
import app.framewell.ui.portable.rememberArchiveActions

@Composable
fun LibraryScreen(editor: EditorViewModel, onOpenSettings: () -> Unit, modifier: Modifier = Modifier) {
    val state by editor.state.collectAsStateWithLifecycle()
    val archives = rememberArchiveActions(editor)
    var creating by rememberSaveable { mutableStateOf(false) }
    Scaffold(
        modifier = modifier.fillMaxSize(),
        topBar = { LibraryTopBar(onOpenSettings, archives.importArchive) },
        floatingActionButton = {
            ExtendedFloatingActionButton(
                onClick = { creating = true },
                icon = { Icon(Icons.Filled.Add, contentDescription = null) },
                text = { Text(stringResource(R.string.library_new_project)) },
            )
        },
    ) { padding ->
        ProjectList(
            state.projects,
            onOpen = { editor.openProject(it.directory) },
            onExport = archives.exportArchive,
            modifier = Modifier.padding(padding),
        )
    }
    if (creating) {
        NewProjectDialog(
            onConfirm = { name ->
                editor.createProject(name)
                creating = false
            },
            onDismiss = { creating = false },
        )
    }
    ArchiveProgressDialog(archives.task, archives.cancel)
}

@Composable
private fun LibraryTopBar(onOpenSettings: () -> Unit, onImportArchive: () -> Unit) {
    TopAppBar(
        title = { Text(stringResource(R.string.app_name)) },
        actions = {
            ArchiveMenu(
                name = R.string.library_more_name,
                detail = R.string.library_more_detail,
                label = R.string.library_import_archive,
                onSelect = onImportArchive,
            )
            IconActionButton(
                icon = Icons.Filled.Settings,
                name = stringResource(R.string.settings_title),
                detail = stringResource(R.string.settings_detail),
                onClick = onOpenSettings,
            )
        },
    )
}

@Composable
private fun ProjectList(
    projects: List<ProjectSummary>,
    onOpen: (ProjectSummary) -> Unit,
    onExport: (ProjectSummary) -> Unit,
    modifier: Modifier,
) {
    if (projects.isEmpty()) {
        Box(modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            Text(stringResource(R.string.library_empty), style = MaterialTheme.typography.bodyLarge)
        }
        return
    }
    LazyColumn(
        modifier = modifier.fillMaxSize(),
        contentPadding = PaddingValues(16.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        items(projects, key = { it.directory.path }) { project ->
            ProjectRow(project, onClick = { onOpen(project) }, onExport = { onExport(project) })
        }
    }
}
