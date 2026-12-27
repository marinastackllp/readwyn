pub(crate) mod add;
pub(crate) mod device_sheet;
pub(crate) mod file_drop;
pub(crate) mod progress;
pub(crate) mod sheet;

#[derive(Default)]
pub(crate) struct ImportSheets {
    pub(crate) books: Option<sheet::ImportSheet>,
    pub(crate) device: Option<device_sheet::DeviceImportSheet>,
}
