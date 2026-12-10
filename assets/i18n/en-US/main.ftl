hello-world = Hello World!
greeting = Hello { $name }!
        .placeholder = Hello Friend!
about = About
simple = simple text
reference = simple text with a reference: { -something }
parameter = text with a { $param }
parameter2 = text one { $param } second { $multi-word-param }
email = text with an EMAIL("example@example.org")
fallback = this should fall back

javascript-required = This page needs JavaScript to load its data.

common-error = Something went wrong. Please try again.
common-retry = Retry
common-cancel = Cancel
common-close = Close


studio-local-studio = Local Studio
studio-navigation = Studio navigation
studio-nav-projects = Projects
studio-nav-assets = Assets
studio-nav-integrations = Integrations
studio-nav-settings = Settings
studio-nav-soon = Soon
studio-storage-local = SQLite · Local


projects-title = Projects
projects-subtitle = Overview of your active screenplays, shot progress, and production specs.
projects-new = New Project
projects-loading = Loading projects
projects-empty-title = No projects yet
projects-empty-body = Create your first project to start organizing scenes, shots, and renders.

projects-toolbar-label = Filter and sort projects
projects-status-filter = Project status filter
projects-filter-all = All Projects
projects-search-label = Search projects
projects-search-placeholder = Search projects...
projects-sort-label = Sort projects
projects-sort-recent = Sort: Last Edited
projects-sort-name = Sort: Name
projects-sort-shots = Sort: Shot Count
projects-no-matches-title = No matching projects
projects-no-matches-body = Try clearing your search query or switching to All Projects.
projects-clear-filters = Clear filters
projects-no-logline = No logline yet.
projects-updated = Updated
projects-scenes-one = scene
projects-scenes-other = scenes
projects-shots-one = shot
projects-shots-other = shots

projects-edit = Edit
projects-assets = Assets
projects-delete = Delete
projects-total = Total
projects-page = Page
projects-previous = Previous
projects-next = Next

projects-form-create-title = New project
projects-form-edit-title = Edit project
projects-form-name = Name
projects-form-logline = Logline
projects-form-status = Status
projects-form-save = Save project
projects-delete-title = Delete project?
projects-delete-body = This removes the project and everything attached to it. This cannot be undone.
projects-delete-confirm = Delete project

projects-toast-created = Project created.
projects-toast-updated = Project updated.
projects-toast-deleted = Project deleted.
projects-toast-save-error = Could not save the project.
projects-toast-delete-error = Could not delete the project.
projects-toast-load-error = Could not load the project.

projects-errors-name-required = Name is required.
projects-errors-name-length = Name must be between 1 and 120 characters.
projects-errors-logline-too_long = Logline must be 2000 characters or fewer.
projects-errors-status-invalid = Choose a valid status.
projects-errors-generic = Check the form and try again.

projects-status-draft = Draft
projects-status-active = Active
projects-status-archived = Archived

assets-title = Assets
assets-choose-subtitle = Choose a project to browse its folders and files.
assets-loading = Loading assets
assets-empty-title = No projects yet
assets-empty-body = Create a project first, then upload its images, audio, and video.
assets-go-projects = Go to projects
assets-project-open = Browse assets
assets-no-logline = No logline yet.
assets-updated = Updated
assets-total = Total
assets-page = Page
assets-previous = Previous
assets-next = Next

assets-folder-subtitle = Folders and files in this project.
assets-breadcrumb-label = Breadcrumb
assets-new-folder = New folder
assets-upload = Upload
assets-drop-hint = Drag files anywhere in this folder, or use Upload.
assets-drop-active = Drop files to upload.
assets-uploading = Uploading...
assets-folders-heading = Folders
assets-files-heading = Files
assets-folder-empty = This folder is empty.
assets-folder-empty-body = Create a folder or drop files here to get started.
assets-no-files = No files in this folder yet.
assets-open-folder = Open folder
assets-file-name = Name
assets-file-type = Type
assets-file-size = Size
assets-file-resolution = Resolution
assets-file-added = Added
assets-none = —
assets-folder-dialog-title = New folder
assets-folder-name = Folder name
assets-folder-create = Create folder
assets-toast-folder-created = Folder created.
assets-toast-uploaded = Files uploaded.
assets-toast-upload-error = Could not upload the files.
assets-toast-load-error = Could not load the folder.
assets-errors-name-required = Folder name is required.
assets-errors-name-too_long = Folder name must be 120 characters or fewer.
assets-errors-name-taken = A folder with that name already exists here.
assets-errors-generic = Check the form and try again.

home-projects-link = Open the Shell-First projects demo

projects-open = Open

project-dashboard-back = Back to projects
project-dashboard-title = Project dashboard
project-dashboard-subtitle = Scenes, shots, prompts, and rendered results.
project-dashboard-loading = Loading project
project-dashboard-scenes = Scenes
project-dashboard-new-scene-title = Add a scene
project-dashboard-new-scene-body = Skyfilm creates the scene's shot and first version automatically.
project-dashboard-slugline = Slugline
project-dashboard-slugline-placeholder = INT. MISSION CONTROL - NIGHT
project-dashboard-summary = Summary
project-dashboard-summary-placeholder = What happens in this scene?
project-dashboard-create-scene = Create scene
project-dashboard-scenes-title = Scenes
project-dashboard-empty-title = No scenes yet
project-dashboard-empty-body = Add your first scene to create its shot and first version.
project-dashboard-scene = Scene
project-dashboard-shot = Shot
project-dashboard-no-shot = No shot yet.
project-dashboard-new-version = New version
project-dashboard-version = Version
project-dashboard-prompt = Prompt
project-dashboard-prompt-placeholder = Describe the shot for the renderer...
project-dashboard-no-prompt = No prompt yet.
project-dashboard-renderer = Renderer
project-dashboard-save = Save version
project-dashboard-render = Render
project-dashboard-rendering = Rendering
project-dashboard-render-background = A render is running in the background. You can keep editing other scenes and prompts.
project-dashboard-completed-hint = This version is complete. Create a new version to render again.
project-dashboard-failed = Render failed
project-dashboard-outputs = Results
project-dashboard-no-outputs = No rendered files yet.
project-dashboard-file-unavailable = File unavailable.
project-dashboard-download = Download

render-status-pending = Pending
render-status-queued = Queued
render-status-rendering = Rendering
render-status-completed = Completed
render-status-failed = Failed

renderer-mock = Mock
renderer-comfyui = ComfyUI Cloud
renderer-comfy_router = Comfy Router

integrations-title = Integrations
integrations-subtitle = Connect the render and production services Skyfilm uses.
integrations-local-note = Keys are stored only in this app's local database and are sent only to their provider.
integrations-loading = Loading integrations
integrations-empty-title = No integrations available
integrations-empty-body = This build has no integration providers registered.

integrations-status-configured = Configured
integrations-status-not-configured = Not configured
integrations-status-untested = Not tested
integrations-status-ok = Connected
integrations-status-error = Connection failed
integrations-status-disabled = Disabled

integrations-health-ok = Connected
integrations-health-missing_key = Add an API key before testing.
integrations-health-invalid_key = The API key was rejected.
integrations-health-insufficient_credits = The account has insufficient credits.
integrations-health-inactive_subscription = The account subscription is inactive.
integrations-health-forbidden = This key is not allowed to access the API.
integrations-health-timeout = The provider did not respond in time.
integrations-health-unreachable = Could not reach the provider.
integrations-health-provider_error = The provider returned a server error.
integrations-health-http_error = The provider returned an unexpected response.
integrations-health-missing_deployment_id = Add a deployment ID before testing.
integrations-health-deployment_not_found = That deployment was not found in this account.
integrations-health-error = Connection failed.

integrations-field-endpoint = Base URL
integrations-field-endpoint-help = The provider API base URL. Leave the default unless you use a proxy.
integrations-field-api-key = API key
integrations-field-api-key-placeholder = Paste your API key
integrations-field-api-key-help = Stored locally. The full key is never shown again.
integrations-field-deployment-id = Deployment ID
integrations-field-deployment-id-placeholder = Paste the deployment ID from RunComfy
integrations-field-deployment-id-help = The serverless deployment this connection renders to. Found on the deployment page in RunComfy.
integrations-key-saved = Key saved
integrations-key-ending-in = Key ending in
integrations-enabled = Enabled

integrations-save = Save
integrations-saving = Saving...
integrations-test = Test connection
integrations-testing = Testing...
integrations-test-saved-hint = Tests the saved configuration. Save changes first.
integrations-remove = Remove connection
integrations-remove-title = Remove integration?
integrations-remove-body = This deletes the stored key and connection settings. Rendered media is not affected.
integrations-remove-confirm = Remove integration
integrations-docs = Documentation
integrations-get-key = Get an API key
integrations-never-checked = Never checked
integrations-last-checked = Last checked

integrations-toast-saved = Integration saved.
integrations-toast-test-ok = Connection successful.
integrations-toast-test-failed = Connection failed.
integrations-toast-removed = Integration removed.
integrations-toast-save-error = Could not save the integration.
integrations-toast-test-error = Could not test the connection.
integrations-toast-remove-error = Could not remove the integration.

integrations-errors-api_key-required = API key is required.
integrations-errors-api_key-too_long = API key is too long.
integrations-errors-deployment_id-required = Deployment ID is required.
integrations-errors-deployment_id-too_long = Deployment ID is too long.
integrations-errors-endpoint_url-invalid = Enter a valid http or https URL.
integrations-errors-endpoint_url-required = Base URL is required.
integrations-errors-endpoint_url-too_long = Base URL is too long.
integrations-errors-base-save_failed = Could not save the integration.
integrations-errors-not_found = This integration is not available.
integrations-errors-generic = Check the form and try again.

integrations-provider-comfyui-name = ComfyUI Cloud
integrations-provider-comfyui-description = Render shot versions on Comfy's managed ComfyUI service.
integrations-provider-runcomfy-name = RunComfy
integrations-provider-runcomfy-description = RunComfy's hosted ComfyUI APIs.
