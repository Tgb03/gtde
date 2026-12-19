use std::path::Path;

use gtde_db::special_search::search_resources::search_resources;
use gtde_error::error::Error;
use serde::{Deserialize, Serialize};
use clap::ValueEnum;



#[derive(Debug, Serialize, Deserialize, Clone, Copy, ValueEnum)]
pub enum SpecialSearch {
    Resources,
}


pub fn special_search(
    env_path: impl AsRef<Path>,
    search: SpecialSearch,
    index: u32,
) -> Result<(), Error> {
    match search {
        SpecialSearch::Resources => search_resources(env_path, index),
    }
}
