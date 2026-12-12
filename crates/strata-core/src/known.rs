//! Curated lists of common StarCraft II ids with display names, used by
//! pickers (unit palette, doodad palette, texture layers).
//!
//! These are *suggestions*: any id the game knows can still be typed in. Ids
//! are the catalog ids written to the Objects file (`UnitType="..."` for
//! units, `Type="..."` for doodads and points) and to `t3Terrain.xml`.

/// One known id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Known {
    pub id: &'static str,
    pub name: &'static str,
}

const fn k(id: &'static str, name: &'static str) -> Known {
    Known { id, name }
}

/// Grouping used by the unit picker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnitGroup {
    Terran,
    Protoss,
    Zerg,
    /// Resources, watchtowers, destructibles and other neutral objects.
    Neutral,
}

impl UnitGroup {
    pub const ALL: [UnitGroup; 4] = [UnitGroup::Terran, UnitGroup::Protoss, UnitGroup::Zerg, UnitGroup::Neutral];

    pub fn label(self) -> &'static str {
        match self {
            UnitGroup::Terran => "Terran",
            UnitGroup::Protoss => "Protoss",
            UnitGroup::Zerg => "Zerg",
            UnitGroup::Neutral => "Neutral",
        }
    }

    pub fn units(self) -> &'static [Known] {
        match self {
            UnitGroup::Terran => TERRAN_UNITS,
            UnitGroup::Protoss => PROTOSS_UNITS,
            UnitGroup::Zerg => ZERG_UNITS,
            UnitGroup::Neutral => NEUTRAL_UNITS,
        }
    }
}

pub const TERRAN_UNITS: &[Known] = &[
    k("SCV", "SCV"),
    k("MULE", "MULE"),
    k("Marine", "Marine"),
    k("Marauder", "Marauder"),
    k("Reaper", "Reaper"),
    k("Ghost", "Ghost"),
    k("Hellion", "Hellion"),
    k("HellionTank", "Hellbat"),
    k("WidowMine", "Widow Mine"),
    k("SiegeTank", "Siege Tank"),
    k("SiegeTankSieged", "Siege Tank (sieged)"),
    k("Cyclone", "Cyclone"),
    k("Thor", "Thor"),
    k("VikingFighter", "Viking (air)"),
    k("VikingAssault", "Viking (ground)"),
    k("Medivac", "Medivac"),
    k("Liberator", "Liberator"),
    k("Raven", "Raven"),
    k("Banshee", "Banshee"),
    k("Battlecruiser", "Battlecruiser"),
    k("CommandCenter", "Command Center"),
    k("OrbitalCommand", "Orbital Command"),
    k("PlanetaryFortress", "Planetary Fortress"),
    k("SupplyDepot", "Supply Depot"),
    k("SupplyDepotLowered", "Supply Depot (lowered)"),
    k("Refinery", "Refinery"),
    k("Barracks", "Barracks"),
    k("EngineeringBay", "Engineering Bay"),
    k("Bunker", "Bunker"),
    k("MissileTurret", "Missile Turret"),
    k("SensorTower", "Sensor Tower"),
    k("Factory", "Factory"),
    k("GhostAcademy", "Ghost Academy"),
    k("Starport", "Starport"),
    k("Armory", "Armory"),
    k("FusionCore", "Fusion Core"),
    k("BarracksTechLab", "Tech Lab (Barracks)"),
    k("BarracksReactor", "Reactor (Barracks)"),
    k("FactoryTechLab", "Tech Lab (Factory)"),
    k("FactoryReactor", "Reactor (Factory)"),
    k("StarportTechLab", "Tech Lab (Starport)"),
    k("StarportReactor", "Reactor (Starport)"),
];

pub const PROTOSS_UNITS: &[Known] = &[
    k("Probe", "Probe"),
    k("Zealot", "Zealot"),
    k("Stalker", "Stalker"),
    k("Sentry", "Sentry"),
    k("Adept", "Adept"),
    k("HighTemplar", "High Templar"),
    k("DarkTemplar", "Dark Templar"),
    k("Archon", "Archon"),
    k("Immortal", "Immortal"),
    k("Colossus", "Colossus"),
    k("Disruptor", "Disruptor"),
    k("Observer", "Observer"),
    k("WarpPrism", "Warp Prism"),
    k("Phoenix", "Phoenix"),
    k("VoidRay", "Void Ray"),
    k("Oracle", "Oracle"),
    k("Tempest", "Tempest"),
    k("Carrier", "Carrier"),
    k("Mothership", "Mothership"),
    k("Nexus", "Nexus"),
    k("Pylon", "Pylon"),
    k("Assimilator", "Assimilator"),
    k("Gateway", "Gateway"),
    k("WarpGate", "Warp Gate"),
    k("Forge", "Forge"),
    k("CyberneticsCore", "Cybernetics Core"),
    k("PhotonCannon", "Photon Cannon"),
    k("ShieldBattery", "Shield Battery"),
    k("TwilightCouncil", "Twilight Council"),
    k("RoboticsFacility", "Robotics Facility"),
    k("Stargate", "Stargate"),
    k("TemplarArchive", "Templar Archives"),
    k("DarkShrine", "Dark Shrine"),
    k("RoboticsBay", "Robotics Bay"),
    k("FleetBeacon", "Fleet Beacon"),
];

pub const ZERG_UNITS: &[Known] = &[
    k("Larva", "Larva"),
    k("Drone", "Drone"),
    k("Overlord", "Overlord"),
    k("Overseer", "Overseer"),
    k("Queen", "Queen"),
    k("Zergling", "Zergling"),
    k("Baneling", "Baneling"),
    k("Roach", "Roach"),
    k("Ravager", "Ravager"),
    k("Hydralisk", "Hydralisk"),
    k("LurkerMP", "Lurker"),
    k("Infestor", "Infestor"),
    k("SwarmHostMP", "Swarm Host"),
    k("Ultralisk", "Ultralisk"),
    k("Mutalisk", "Mutalisk"),
    k("Corruptor", "Corruptor"),
    k("BroodLord", "Brood Lord"),
    k("Viper", "Viper"),
    k("Hatchery", "Hatchery"),
    k("Lair", "Lair"),
    k("Hive", "Hive"),
    k("Extractor", "Extractor"),
    k("SpawningPool", "Spawning Pool"),
    k("EvolutionChamber", "Evolution Chamber"),
    k("RoachWarren", "Roach Warren"),
    k("BanelingNest", "Baneling Nest"),
    k("SpineCrawler", "Spine Crawler"),
    k("SporeCrawler", "Spore Crawler"),
    k("HydraliskDen", "Hydralisk Den"),
    k("LurkerDenMP", "Lurker Den"),
    k("InfestationPit", "Infestation Pit"),
    k("Spire", "Spire"),
    k("GreaterSpire", "Greater Spire"),
    k("NydusNetwork", "Nydus Network"),
    k("UltraliskCavern", "Ultralisk Cavern"),
    k("CreepTumorBurrowed", "Creep Tumor"),
];

pub const NEUTRAL_UNITS: &[Known] = &[
    k("MineralField", "Mineral Field"),
    k("MineralField750", "Mineral Field (750)"),
    k("RichMineralField", "Rich Mineral Field"),
    k("RichMineralField750", "Rich Mineral Field (750)"),
    k("LabMineralField", "Lab Mineral Field"),
    k("LabMineralField750", "Lab Mineral Field (750)"),
    k("VespeneGeyser", "Vespene Geyser"),
    k("RichVespeneGeyser", "Rich Vespene Geyser"),
    k("SpacePlatformGeyser", "Space Platform Geyser"),
    k("ProtossVespeneGeyser", "Protoss Vespene Geyser"),
    k("XelNagaTower", "Xel'Naga Tower"),
    k("DestructibleRock6x6", "Destructible Rocks (6x6)"),
    k("DestructibleDebris6x6", "Destructible Debris (6x6)"),
    k("DestructibleRockEx16x6", "Destructible Rocks (6x6, alt)"),
    k("DestructibleRockEx14x4", "Destructible Rocks (4x4)"),
    k("DestructibleRampDiagonalHugeULBR", "Destructible Ramp Rocks (UL-BR)"),
    k("DestructibleRampDiagonalHugeBLUR", "Destructible Ramp Rocks (BL-UR)"),
    k("DestructibleDebrisRampDiagonalHugeULBR", "Destructible Ramp Debris (UL-BR)"),
    k("DestructibleDebrisRampDiagonalHugeBLUR", "Destructible Ramp Debris (BL-UR)"),
    k("UnbuildableRocksDestructible", "Unbuildable Rocks"),
    k("UnbuildableBricksDestructible", "Unbuildable Bricks"),
    k("UnbuildablePlatesDestructible", "Unbuildable Plates"),
];

/// Every known unit, tagged with its group.
pub fn all_units() -> impl Iterator<Item = (UnitGroup, &'static Known)> {
    UnitGroup::ALL.into_iter().flat_map(|g| g.units().iter().map(move |u| (g, u)))
}

/// Display name for a unit id, if it is in the curated lists.
pub fn unit_name(id: &str) -> Option<&'static str> {
    all_units().find(|(_, u)| u.id == id).map(|(_, u)| u.name)
}

/// Suggested `type_id` prefixes that should be owned by the neutral player
/// (resources, towers, destructibles) when placed.
pub fn is_neutral_unit(id: &str) -> bool {
    NEUTRAL_UNITS.iter().any(|u| u.id == id)
}

/// Point types (`<ObjectPoint Type="...">`). Start locations are points, not units.
pub const POINT_NORMAL: &str = "Normal";
pub const POINT_START_LOCATION: &str = "StartLoc";
pub const POINT_TYPES: &[Known] = &[k(POINT_NORMAL, "Point"), k(POINT_START_LOCATION, "Start location")];

/// Doodad types seen in shipped and community maps.
pub const DOODADS: &[Known] = &[
    k("Rock", "Rock"),
    k("RockLarge", "Rock (large)"),
    k("RockGiant", "Rock (giant)"),
    k("RockArch", "Rock arch"),
    k("RockWaterfall", "Rock waterfall"),
    k("CliffSpires", "Cliff spires"),
    k("CrystalLarge", "Crystal (large)"),
    k("CrystalHuge", "Crystal (huge)"),
    k("Aiur_Tree_Large", "Aiur tree (large)"),
    k("Aiur_Trees_Giant", "Aiur trees (giant)"),
    k("Aiur_Trees_Log", "Aiur log"),
    k("Aiur_Trees_Log_Small", "Aiur log (small)"),
    k("AgriaDebris", "Agria debris"),
    k("CharCrater", "Char crater"),
    k("MarSaraCrack", "Mar Sara crack"),
    k("Waterfall", "Waterfall"),
    k("TarBubble", "Tar bubble"),
    k("TarSludge", "Tar sludge"),
    k("CaveEntrance", "Cave entrance"),
    k("PipesLong", "Pipes (long)"),
    k("AlarmLight", "Alarm light"),
    k("CableLight", "Cable light"),
    k("XelNaga_EnergyStreaks", "Xel'Naga energy streaks"),
    k("XelNaga_Shrine_Long_Cliff", "Xel'Naga shrine (cliff)"),
    k("Void_Mist", "Void mist"),
];

pub fn doodad_name(id: &str) -> Option<&'static str> {
    DOODADS.iter().find(|d| d.id == id).map(|d| d.name)
}

/// Terrain textures grouped by tileset family (the `tileSet` / texture set).
pub struct TextureFamily {
    pub tileset: &'static str,
    pub label: &'static str,
    pub textures: &'static [Known],
}

const fn family(tileset: &'static str, label: &'static str, textures: &'static [Known]) -> TextureFamily {
    TextureFamily { tileset, label, textures }
}

/// Shared by New Map, map properties, the paint picker and MCP. The first
/// texture is used for a new map. Custom terrain ids remain valid.
pub const TEXTURE_FAMILIES: &[TextureFamily] = &[
    family("Agria", "Agria (grassland)", &[
        k("AgriaDirt", "Dirt"), k("AgriaDirtRough", "Rough dirt"),
        k("AgriaRock", "Rock"), k("AgriaGrassYellow", "Yellow grass"),
        k("AgriaGrassGreen", "Green grass"), k("AgriaFoliage", "Foliage"),
        k("AgriaCrops", "Crops"), k("AgriaConcrete", "Concrete"),
    ]),
    family("Aiur", "Aiur", &[
        k("AiurDirt", "Dirt"), k("AiurGrass", "Grass"),
        k("AiurRock", "Rock"), k("AiurTiles", "Tiles"),
        k("AiurSmallBricks", "Small bricks"), k("AiurLargeBricks", "Large bricks"),
        k("AiurGrunge", "Grunge"), k("AiurCreepHoles", "Creep holes"),
    ]),
    family("Avernus", "Avernus", &[
        k("AvernusMetal", "Metal"), k("AvernusSmallTiles", "Small tiles"),
        k("AvernusLargeTiles", "Large tiles"), k("AvernusMesh", "Mesh"),
        k("AvernusPlates", "Plates"), k("AvernusPanels", "Panels"),
        k("AvernusDirt", "Dirt"), k("AvernusRock", "Rock"),
    ]),
    family("BelShir", "Bel'Shir (jungle)", &[
        k("BelShirDirtLight", "Light dirt"), k("BelShirDirtDark", "Dark dirt"),
        k("BelShirBrush", "Brush"), k("BelShirGrassLight", "Light grass"),
        k("BelShirGrassDark", "Dark grass"), k("BelShirSmallTiles", "Small tiles"),
        k("BelShirBricksSmall", "Bricks small"), k("BelShirBricksLarge", "Bricks large"),
    ]),
    family("BraxisAlpha", "Braxis Alpha (platform)", &[
        k("BraxisAlphaMetal", "Metal"), k("BraxisAlphaMetalDetail", "Metal detail"),
        k("BraxisAlphaPlates", "Plates"), k("BraxisAlphaDarkPlates", "Dark plates"),
        k("BraxisAlphaWreckedPlates", "Wrecked plates"), k("BraxisAlphaMesh", "Mesh"),
        k("BraxisAlphaRust", "Rust"), k("BraxisAlphaRock", "Rock"),
    ]),
    family("Castanar", "Castanar", &[
        k("CastanarPanels", "Panels"), k("CastanarTiles", "Tiles"),
        k("CastanarSmallTiles", "Small tiles"), k("CastanarGrid", "Grid"),
        k("CastanarRock", "Rock"), k("CastanarMetal", "Metal"),
        k("CastanarMesh", "Mesh"), k("CastanarGrating", "Grating"),
    ]),
    family("Char", "Char (volcanic)", &[
        k("CharDirt", "Dirt"), k("CharDirtLight", "Light dirt"),
        k("CharDirtCracked", "Cracked dirt"), k("CharSponge", "Sponge"),
        k("CharMud", "Mud"), k("CharRock", "Rock"),
        k("CharRedCracks", "Red cracks"), k("CharLavaCracks", "Lava cracks"),
    ]),
    family("Haven", "Haven", &[
        k("HavenDirt", "Dirt"), k("HavenLeaves", "Leaves"),
        k("HavenGrassDark", "Dark grass"), k("HavenGrass", "Grass"),
        k("HavenGrassLight", "Light grass"), k("HavenGrassRocky", "Rocky grass"),
        k("HavenRockSmooth", "Smooth rock"), k("HavenRockRough", "Rough rock"),
    ]),
    family("IceWorld", "Ice World", &[
        k("IceWorld1", "Surface 1"), k("IceWorld2", "Surface 2"),
        k("IceWorld3", "Surface 3"), k("IceWorld4", "Surface 4"),
        k("IceWorld5", "Surface 5"), k("IceWorld6", "Surface 6"),
        k("IceWorld7", "Surface 7"), k("IceWorld8", "Surface 8"),
    ]),
    family("Korhal", "Korhal (city)", &[
        k("Korhal1", "Surface 1"), k("Korhal2", "Surface 2"),
        k("Korhal3", "Surface 3"), k("Korhal4", "Surface 4"),
        k("Korhal5", "Surface 5"), k("Korhal6", "Surface 6"),
        k("Korhal7", "Surface 7"), k("Korhal8", "Surface 8"),
    ]),
    family("MarSara", "Mar Sara (desert)", &[
        k("MarSaraDirt", "Dirt"), k("MarSaraSand", "Sand"),
        k("MarSaraRocky", "Rocky"), k("MarSaraDirtCracked", "Cracked dirt"),
        k("MarSaraDarkSand", "Dark sand"), k("MarSaraBlackenedRock", "Blackened rock"),
        k("MarSaraConcrete", "Concrete"), k("MarSaraPanels", "Panels"),
    ]),
    family("Meinhoff", "Meinhoff", &[
        k("MeinhoffSandDunes", "Sand dunes"), k("MeinhoffWhiteSand", "White sand"),
        k("MeinhoffRoughSand", "Rough sand"), k("MeinhoffCraters", "Craters"),
        k("MeinhoffRock", "Rock"), k("MeinhoffConcrete", "Concrete"),
        k("MeinhoffPanels", "Panels"), k("MeinhoffGrating", "Grating"),
    ]),
    family("Monlyth", "Monlyth", &[
        k("MonlythDirt", "Dirt"), k("MonlythDunes", "Dunes"),
        k("MonlythSand", "Sand"), k("MonlythCracked", "Cracked"),
        k("MonlythRock", "Rock"), k("MonlythTiles", "Tiles"),
        k("MonlythBricks", "Bricks"), k("MonlythPlates", "Plates"),
    ]),
    family("NewFolsom", "New Folsom", &[
        k("NewFolsomDirt", "Dirt"), k("NewFolsomSand", "Sand"),
        k("NewFolsomDirtCracked", "Cracked dirt"), k("NewFolsomRock", "Rock"),
        k("NewFolsomConcrete", "Concrete"), k("NewFolsomTiles", "Tiles"),
        k("NewFolsomGrating", "Grating"), k("NewFolsomMesh", "Mesh"),
    ]),
    family("Redstone", "Redstone", &[
        k("RedstoneDirt", "Dirt"), k("RedstoneRockyDirt", "Rocky dirt"),
        k("RedstoneRough", "Rough"), k("RedstoneFossils", "Fossils"),
        k("RedstoneMud", "Mud"), k("RedstonePanels", "Panels"),
        k("RedstoneRock", "Rock"), k("RedstoneLavaCracks", "Lava cracks"),
    ]),
    family("Shakuras", "Shakuras", &[
        k("ShakurasSand", "Sand"), k("ShakurasSandDark", "Dark sand"),
        k("ShakurasDirtCracked", "Cracked dirt"), k("ShakurasStone", "Stone"),
        k("ShakurasRockCracked", "Cracked rock"), k("ShakurasRockRough", "Rough rock"),
        k("ShakurasBricks", "Bricks"), k("ShakurasHextiles", "Hextiles"),
    ]),
    family("Tarsonis", "Tarsonis", &[
        k("TarsonisDirt", "Dirt"), k("TarsonisDirtRough", "Rough dirt"),
        k("TarsonisGrass", "Grass"), k("TarsonisCracks", "Cracks"),
        k("TarsonisRubble", "Rubble"), k("TarsonisConcrete", "Concrete"),
        k("TarsonisDetail", "Detail"), k("TarsonisPlating", "Plating"),
    ]),
    family("Typhon", "Typhon", &[
        k("Typhon1", "Surface 1"), k("Typhon2", "Surface 2"),
        k("Typhon3", "Surface 3"), k("Typhon4", "Surface 4"),
        k("Typhon5", "Surface 5"), k("Typhon6", "Surface 6"),
        k("Typhon7", "Surface 7"), k("Typhon8", "Surface 8"),
    ]),
    family("Ulaan", "Ulaan", &[
        k("UlaanDirt", "Dirt"), k("UlaanDirtCracked", "Cracked dirt"),
        k("UlaanSand", "Sand"), k("UlaanPebbles", "Pebbles"),
        k("UlaanRocky", "Rocky"), k("UlaanStone", "Stone"),
        k("UlaanGrunge", "Grunge"), k("UlaanRoughRock", "Rough rock"),
    ]),
    family("Ulnar", "Ulnar (ruins)", &[
        k("UlnarDirt", "Dirt"), k("UlnarCracks", "Cracks"),
        k("UlnarRubble", "Rubble"), k("UlnarRock", "Rock"),
        k("UlnarJunk", "Junk"), k("UlnarHull1", "Hull 1"),
        k("UlnarHull2", "Hull 2"), k("UlnarHull3", "Hull 3"),
    ]),
    family("Valhalla", "Valhalla", &[
        k("Valhalla1", "Surface 1"), k("Valhalla2", "Surface 2"),
        k("Valhalla3", "Surface 3"), k("Valhalla4", "Surface 4"),
        k("Valhalla5", "Surface 5"), k("Valhalla6", "Surface 6"),
        k("Valhalla7", "Surface 7"), k("Valhalla8", "Surface 8"),
    ]),
    family("Xil", "Xil", &[
        k("XilDirt", "Dirt"), k("XilDirtCracked", "Cracked dirt"),
        k("XilSand", "Sand"), k("XilSandCracked", "Cracked sand"),
        k("XilRockCracked", "Cracked rock"), k("XilDirtRocky", "Rocky dirt"),
        k("XilGrass", "Grass"), k("XilRockDark", "Dark rock"),
    ]),
    family("Zerus", "Zerus (primal)", &[
        k("Zerus1", "Surface 1"), k("Zerus2", "Surface 2"),
        k("Zerus3", "Surface 3"), k("Zerus4", "Surface 4"),
        k("Zerus5", "Surface 5"), k("Zerus6", "Surface 6"),
        k("Zerus7", "Surface 7"), k("Zerus8", "Surface 8"),
    ]),
    family("ZhakulDas", "Zhakul’Das", &[
        k("ZhakulDasGrass", "Grass"), k("ZhakulDasDirtCracked", "Cracked dirt"),
        k("ZhakulDasDirtRough", "Rough dirt"), k("ZhakulDasDarkRock", "Dark rock"),
        k("ZhakulDasLightRock", "Light rock"), k("ZhakulDasMercuryCracks", "Mercury cracks"),
        k("ZhakulDasTiles", "Tiles"), k("ZhakulDasBricks", "Bricks"),
    ]),
];

pub fn texture_family(tileset: &str) -> Option<&'static TextureFamily> {
    let id = tileset.trim().replace([' ', '\'', '’'], "");
    let id = if id.eq_ignore_ascii_case("Braxis") { "BraxisAlpha" } else { &id };
    TEXTURE_FAMILIES.iter().find(|f| f.tileset.eq_ignore_ascii_case(id))
}

/// Textures for a tileset (case-insensitive), or every known texture if the
/// tileset has no curated list.
pub fn textures_for(tileset: &str) -> Vec<&'static Known> {
    match texture_family(tileset) {
        Some(family) => family.textures.iter().collect(),
        None => TEXTURE_FAMILIES.iter().flat_map(|f| f.textures.iter()).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn ids_are_unique_and_non_empty() {
        let mut seen = HashSet::new();
        for (_, u) in all_units() {
            assert!(!u.id.is_empty() && !u.name.is_empty());
            assert!(!u.id.contains(' '), "{} has a space", u.id);
            assert!(seen.insert(u.id), "duplicate unit id {}", u.id);
        }
        let mut seen = HashSet::new();
        for d in DOODADS {
            assert!(seen.insert(d.id), "duplicate doodad id {}", d.id);
        }
    }

    #[test]
    fn tilesets_have_distinct_paint_choices_and_a_matching_start_layer() {
        let mut ids = HashSet::new();
        for f in TEXTURE_FAMILIES {
            assert!(ids.insert(f.tileset));
            assert_eq!(f.textures.len(), crate::terrain::MAX_TEXTURE_LAYERS);
            assert_eq!(f.textures.iter().map(|t| t.id).collect::<HashSet<_>>().len(), f.textures.len());
            let mut doc = crate::MapDocument::new("Test", 16, 16);
            doc.set_starting_tileset(f.tileset);
            assert_eq!(doc.terrain.layers[0].texture, f.textures[0].id);
        }
        assert_eq!(texture_family("Bel'Shir").unwrap().tileset, "BelShir");
        assert_eq!(texture_family("Mar Sara").unwrap().tileset, "MarSara");
        assert_eq!(texture_family("braxis").unwrap().tileset, "BraxisAlpha");
        assert!(texture_family("MyCustomTerrain").is_none());
    }

    #[test]
    fn lookups() {
        assert_eq!(unit_name("HellionTank"), Some("Hellbat"));
        assert!(is_neutral_unit("MineralField750"));
        assert!(!is_neutral_unit("Marine"));
        assert!(textures_for("agria").iter().any(|t| t.id == "AgriaGrassGreen"));
        assert!(!textures_for("Unknown").is_empty());
    }
}
