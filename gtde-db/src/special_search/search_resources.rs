use std::path::Path;

use gtde_error::error::Error;
use tabled::{builder::Builder, settings::Style};

use crate::datablocks::datablock_wrapper::DatablockWrapper;


pub fn search_resources(
    env_path: impl AsRef<Path>,
    index: u32,
) -> Result<(), Error> {
    let path = env_path.as_ref()
        .join("plugins");

    let level_layout_db: DatablockWrapper<serde_json::Value> = DatablockWrapper::load_datablock(&path, "GameData_LevelLayoutDataBlock_bin")?;
    let entry = level_layout_db.get_block(index)
        .ok_or(Error::NoMatchingDataBlockID(index))?;
    let zones = entry.data.as_object().ok_or(Error::InvalidJSONObject)?
        .get("Zones")
        .ok_or(Error::InvalidJSONObject)?
        .as_array()
        .ok_or(Error::InvalidJSONObject)?
        .iter()
        .filter_map(|e| e.as_object())
        .filter_map(|e| 
            (
                e.get("LocalIndex")?,
                [
                    e.get("HealthMulti").map(|e| e.as_f64()).flatten(),
                    e.get("DisinfectionMulti").map(|e| e.as_f64()).flatten(),
                    e.get("WeaponAmmoMulti").map(|e| e.as_f64()).flatten(),
                    e.get("ToolAmmoMulti").map(|e| e.as_f64()).flatten(),
                ]
            ).into()
        );

    let mut builder = Builder::default();
    builder.push_record(["Index", "Medi", "Disi", "Ammo", "Tool"]);
    
    for (index, data) in zones {
        let mut record = [""; 5];
        let text = index.to_string();
        let data = data.map(|n| match n {
            Some(n) => format!("{n:.2}"),
            None => "".to_string()
        });
        record[0] = &text;
        record[1] = &data[0];
        record[2] = &data[1];
        record[3] = &data[2];
        record[4] = &data[3];

        builder.push_record(record);
    } 

    let mut table = builder.build();
    table.with(Style::modern());
    println!("{}", table.to_string());
    
    Ok(())
}
