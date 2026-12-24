use crate::*;

impl Library3dCalls for Core {
    fn library_3d_settings(&self) -> ApiResult<ryn_api::Library3dSettings> {
        Ok(config::Settings::read(&self.paths)?.library_3d)
    }

    fn set_library_3d_settings(&self, settings: &ryn_api::Library3dSettings) -> ApiResult<()> {
        config::Settings::update_set(&self.paths, &["/library_3d".to_owned()], |stored| {
            // Only a download and a removal change the yes: a window can send an old copy of it.
            stored.library_3d = ryn_api::Library3dSettings {
                materials: stored.library_3d.materials,
                ..settings.clone()
            };
            Ok(())
        })
    }

    fn library_3d_materials(&self, tier: Option<&str>) -> ApiResult<ryn_api::Library3dMaterials> {
        self.assets_fields
            .materials
            .library_3d_materials_state(self, tier)
    }

    fn download_library_3d_materials(&self, tier: &str) -> ApiResult<()> {
        self.assets_fields
            .materials
            .start_library_3d_materials(self, tier)
    }

    fn stop_library_3d_materials_download(&self) -> ApiResult<()> {
        self.assets_fields.materials.stop_library_3d_materials();
        Ok(())
    }

    fn remove_library_3d_materials(&self) -> ApiResult<()> {
        self.assets_fields
            .materials
            .remove_library_3d_materials_files(self)
    }

    fn library_3d_books(&self, library: &LibraryId) -> ApiResult<Vec<ryn_api::Library3dBook>> {
        library3d::books(self, library)
    }

    fn library_3d_cover(&self, library: &LibraryId, book: BookId) -> ApiResult<Option<Vec<u8>>> {
        spines::library_3d_cover(self, library, book)
    }

    fn library_3d_spines(
        &self,
        library: &LibraryId,
        books: &[BookId],
    ) -> ApiResult<Vec<Option<ryn_api::Library3dSpine>>> {
        spines::library_3d_spines(self, library, books)
    }
}
