use serde::{Deserialize, Serialize};

use crate::generated::EnumWrapper;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ComplexResourceSetDataBlock {
    pub bundle_name: EnumWrapper<AssetBundleName>,
    pub complex_type: EnumWrapper<ComplexType>,
    #[serde(rename = "CustomGeomorphs_Challenge_1x1")]
    pub custom_geomorphs_challenge_1_x1: Vec<ResourceData>,
    #[serde(rename = "CustomGeomorphs_Exit_1x1")]
    pub custom_geomorphs_exit_1_x1: Vec<ResourceData>,
    #[serde(rename = "CustomGeomorphs_Objective_1x1")]
    pub custom_geomorphs_objective_1_x1: Vec<ResourceData>,
    pub double_drop_plugs_no_gates: Vec<ResourceData>,
    pub double_drop_plugs_with_gates: Vec<ResourceData>,
    #[serde(rename = "ElevatorShafts_1x1")]
    pub elevator_shafts_1_x1: Vec<ResourceData>,
    #[serde(rename = "GeomorphTiles_1x1")]
    pub geomorph_tiles_1_x1: Vec<ResourceData>,
    #[serde(rename = "GeomorphTiles_2x1")]
    pub geomorph_tiles_2_x1: Vec<ResourceData>,
    #[serde(rename = "GeomorphTiles_2x2")]
    pub geomorph_tiles_2_x2: Vec<ResourceData>,
    #[serde(rename = "Ladders_05m")]
    pub ladders_05_m: Vec<ResourceData>,
    #[serde(rename = "Ladders_1m")]
    pub ladders_1_m: Vec<ResourceData>,
    #[serde(rename = "Ladders_2m")]
    pub ladders_2_m: Vec<ResourceData>,
    #[serde(rename = "Ladders_4m")]
    pub ladders_4_m: Vec<ResourceData>,
    #[serde(rename = "Ladders_Bottom")]
    pub ladders_bottom: Vec<ResourceData>,
    #[serde(rename = "Ladders_Top")]
    pub ladders_top: Vec<ResourceData>,
    pub large_apex_gates: Vec<ResourceData>,
    pub large_bulkhead_gates: Vec<ResourceData>,
    pub large_destroyed_caps: Vec<ResourceData>,
    pub large_main_path_bulkhead_gates: Vec<ResourceData>,
    pub large_security_gates: Vec<ResourceData>,
    pub large_wall_and_destroyed_caps: Vec<ResourceData>,
    pub large_wall_caps: Vec<ResourceData>,
    pub large_weak_gates: Vec<ResourceData>,
    pub level_gen_config: LevelGenConfig,
    pub medium_apex_gates: Vec<ResourceData>,
    pub medium_bulkhead_gates: Vec<ResourceData>,
    pub medium_destroyed_caps: Vec<ResourceData>,
    pub medium_main_path_bulkhead_gates: Vec<ResourceData>,
    pub medium_security_gates: Vec<ResourceData>,
    pub medium_wall_and_destroyed_caps: Vec<ResourceData>,
    pub medium_wall_caps: Vec<ResourceData>,
    pub medium_weak_gates: Vec<ResourceData>,
    pub plug_caps: Vec<ResourceData>,
    pub primare_sub_complex_used: EnumWrapper<SubComplex>,
    pub randomize_geomorph_order: bool,
    pub single_drop_plugs_no_gates: Vec<ResourceData>,
    pub single_drop_plugs_with_gates: Vec<ResourceData>,
    pub small_apex_gates: Vec<ResourceData>,
    pub small_bulkhead_gates: Vec<ResourceData>,
    pub small_destroyed_caps: Vec<ResourceData>,
    pub small_main_path_bulkhead_gates: Vec<ResourceData>,
    pub small_security_gates: Vec<ResourceData>,
    pub small_wall_and_destroyed_caps: Vec<ResourceData>,
    pub small_wall_caps: Vec<ResourceData>,
    pub small_weak_gates: Vec<ResourceData>,
    pub straight_plugs_no_gates: Vec<ResourceData>,
    pub straight_plugs_with_gates: Vec<ResourceData>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct LevelGenConfig {
    pub altitude_offset: f64,
    pub cell_dimension: f64,
    pub grid_size: i64,
    pub level_progression: EnumWrapper<LgLevelProgression>,
    pub transition_direction: EnumWrapper<LgFloorTransitionDirection>,
}

#[derive(Serialize, Deserialize)]
pub enum LgLevelProgression {
    #[serde(rename = "EndLevel")]
    EndLevel,
    #[serde(rename = "MidLevel")]
    MidLevel,
    #[serde(rename = "StartLevel")]
    StartLevel,
}

#[derive(Serialize, Deserialize)]
pub enum LgFloorTransitionDirection {
    #[serde(rename = "FloorDown")]
    FloorDown,
    #[serde(rename = "FloorUp")]
    FloorUp,
}

#[derive(Serialize, Deserialize)]
pub enum AssetBundleName {
    #[serde(rename = "Complex_Mining")]
    ComplexMining,
    #[serde(rename = "Complex_Service")]
    ComplexService,
    #[serde(rename = "Complex_Shared")]
    ComplexShared,
    #[serde(rename = "Complex_Tech")]
    ComplexTech,
    Enemies,
    #[serde(rename = "Gear_Material")]
    GearMaterial,
    #[serde(rename = "Gear_Melee_Handle")]
    GearMeleeHandle,
    #[serde(rename = "Gear_Melee_Head")]
    GearMeleeHead,
    #[serde(rename = "Gear_Melee_Neck")]
    GearMeleeNeck,
    #[serde(rename = "Gear_Melee_Pommel")]
    GearMeleePommel,
    #[serde(rename = "Gear_Tool_Delivery")]
    GearToolDelivery,
    #[serde(rename = "Gear_Tool_Grip")]
    GearToolGrip,
    #[serde(rename = "Gear_Tool_Main")]
    GearToolMain,
    #[serde(rename = "Gear_Tool_Payload")]
    GearToolPayload,
    #[serde(rename = "Gear_Tool_Screen")]
    GearToolScreen,
    #[serde(rename = "Gear_Tool_Targeting")]
    GearToolTargeting,
    #[serde(rename = "Gear_Weapon_Flashlight")]
    GearWeaponFlashlight,
    #[serde(rename = "Gear_Weapon_Front")]
    GearWeaponFront,
    #[serde(rename = "Gear_Weapon_Mag")]
    GearWeaponMag,
    #[serde(rename = "Gear_Weapon_Receiver")]
    GearWeaponReceiver,
    #[serde(rename = "Gear_Weapon_Sight")]
    GearWeaponSight,
    #[serde(rename = "Gear_Weapon_Stock")]
    GearWeaponStock,
    None,
    Startup,
}

#[derive(Serialize, Deserialize)]
pub enum ComplexType {
    Mining,
    Service,
    Tech,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ResourceData {
    pub prefab: String,
    pub shard: EnumWrapper<AssetBundleShard>,
    pub sub_complex: EnumWrapper<SubComplex>,
}

#[derive(Serialize, Deserialize)]
pub enum SubComplex {
    All,
    #[serde(rename = "DataCenter")]
    DataCenter,
    #[serde(rename = "DigSite")]
    DigSite,
    Floodways,
    Gardens,
    Lab,
    #[serde(rename = "Mining_Portal")]
    MiningPortal,
    #[serde(rename = "Mining_Reactor")]
    MiningReactor,
    #[serde(rename = "Plug_SubComplex_Transition")]
    PlugSubComplexTransition,
    Refinery,
    Storage,
    #[serde(rename = "Tech_Portal")]
    TechPortal,
    #[serde(rename = "Tech_Reactor")]
    TechReactor,
}

#[derive(Serialize, Deserialize)]
pub enum AssetBundleShard {
    S1,
    S2,
    S3,
    S4,
    S5,
    S6,
    S7,
    S8,
    S9,
    S10,
    S11,
    S12,
    S13,
    S14,
    S15,
    S16,
    S17,
    S18,
    S19,
    S20,
}