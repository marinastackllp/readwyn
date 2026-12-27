pub(crate) mod add;
pub(crate) mod device_sheet;
pub(crate) mod file_drop;
pub(crate) mod progress;
pub(crate) mod sheet;

/// The import of a library from a folder, and the import of the books of a device.
#[derive(Default)]
pub(crate) struct ImportSheets {
    pub(crate) books: Option<sheet::ImportSheet>,
    pub(crate) device: Option<device_sheet::DeviceImportSheet>,
}
