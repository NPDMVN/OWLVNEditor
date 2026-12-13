//! Generators & managers for 320 Six-Realms Orbs (`SixCycleOrbData`) and
//! 184+ Lv.5 Rainbow Realmsouls (`ExclusiveSixRealmBallSave`) verified directly
//! from Otherworld Legends v3.9.0 (`GameLogic.dll` & official Excel configs).

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::error::{OwlError, OwlResult};
use crate::nrbf::{NrbfDict, NrbfDictKind};
use crate::session::OwlSession;

pub const MAX_SIX_CYCLE_ORBS: usize = 320;
pub const TARGET_ESR_BALLS_PER_HERO: usize = 4;
pub const MAX_ESR_BALL_LEVEL: i32 = 5;

/// Verified `SixCycleOrbConfig.YuDaoAvailableBuffIDs` from `GameLogic.dll` v3.9.0.
pub const YUDAO_DEBUFFS: &[&str] = &[
    "DefaultBurnDebuff",
    "DefaultLightningDebuff",
    "DefaultChillDebuff",
    "DefaultPoisonDebuff",
    "DefaultBrittleDebuff",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SixCycleOrbAffixJson {
    pub id: String,
    pub data_string: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SixCycleOrbJson {
    pub guid: String,
    pub six_cycle_orb_type: String,
    pub major_affix_data: SixCycleOrbAffixJson,
    pub minor_affix_datas: Vec<SixCycleOrbAffixJson>,
    pub has_read: bool,
    pub is_marked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EsrAffixJson {
    #[serde(rename = "affixIDName")]
    pub affix_id_name: String,
    #[serde(rename = "affixUniqueSaveDataStr")]
    pub affix_unique_save_data_str: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EsrBallJson {
    pub for_hero_body: String,
    #[serde(rename = "uniqueID")]
    pub unique_id: i32,
    pub flag_values: i32,
    pub ball_level: i32,
    pub affix_data: Vec<EsrAffixJson>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AccountEsrSeedInfo {
    character_random_seed: i32,
    character_seed_used_count: i32,
    fixed_seed_mask: i32,
    #[serde(rename = "previousEsrBallID")]
    previous_esr_ball_id: i32,
}

#[derive(Debug, Clone, Copy)]
struct OrbAffixDef {
    id: &'static str,
    needs_debuff: bool,
    exclusive_tag2: bool,
    #[allow(dead_code)]
    max_stack: u8,
}

const GENERIC_MINORS: &[OrbAffixDef] = &[
    OrbAffixDef { id: "GenericDmgUp", needs_debuff: false, exclusive_tag2: false, max_stack: 2 },
    OrbAffixDef { id: "GenericDmgUpToEliteAndBoss", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
    OrbAffixDef { id: "GenericCritDmgUp", needs_debuff: false, exclusive_tag2: false, max_stack: 2 },
    OrbAffixDef { id: "GenericShieldUp", needs_debuff: false, exclusive_tag2: false, max_stack: 2 },
    OrbAffixDef { id: "GenericHealthUp", needs_debuff: false, exclusive_tag2: false, max_stack: 2 },
    OrbAffixDef { id: "GenericMoveSpeedUp", needs_debuff: false, exclusive_tag2: false, max_stack: 2 },
    OrbAffixDef { id: "GenericMoreSoulGem", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
];

struct RealmPool {
    orb_type: &'static str,
    major_id: &'static str,
    major_needs_debuff: bool,
    minors: &'static [OrbAffixDef],
}

const REALM_POOLS: &[RealmPool] = &[
    RealmPool {
        orb_type: "RenDao",
        major_id: "RenDaoStartWithMoreGold",
        major_needs_debuff: false,
        minors: &[
            OrbAffixDef { id: "RenDaoFreePurchase", needs_debuff: false, exclusive_tag2: true, max_stack: 1 },
            OrbAffixDef { id: "RenDaoGoldToStats", needs_debuff: false, exclusive_tag2: true, max_stack: 1 },
            OrbAffixDef { id: "RenDaoGoldSpentDmgUp", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "RenDaoExtraGoldOnKillBoss", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "RenDaoCheapFirstItemAndWeapon", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "RenDaoUseGoldToRespawn", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "RenDaoGainGoldMaxHealthInc", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "RenDaoDropGoldOnKillStatusEffect", needs_debuff: true, exclusive_tag2: false, max_stack: 1 },
        ],
    },
    RealmPool {
        orb_type: "ShouDao",
        major_id: "ShouDaoGreyWolfCompanion",
        major_needs_debuff: false,
        minors: &[
            OrbAffixDef { id: "ShouDaoPercentageDamage", needs_debuff: false, exclusive_tag2: true, max_stack: 1 },
            OrbAffixDef { id: "ShouDaoPowerfulPet", needs_debuff: false, exclusive_tag2: true, max_stack: 1 },
            OrbAffixDef { id: "ShouDaoHeroHealthToPetDmg", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "ShouDaoPetTaunt", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "ShouDaoPreventDeathWithBuff", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "ShouDaoPetHealMasterOnKill", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "ShouDaoPetStiffRes", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "ShouDaoPetApplyDebuff", needs_debuff: true, exclusive_tag2: false, max_stack: 1 },
        ],
    },
    RealmPool {
        orb_type: "GuiDao",
        major_id: "GuiDaoPerfectDodgeInvisible",
        major_needs_debuff: false,
        minors: &[
            OrbAffixDef { id: "GuiDaoEveryDodgeIsPerfect", needs_debuff: false, exclusive_tag2: true, max_stack: 1 },
            OrbAffixDef { id: "GuiDaoPerfectDodgeCreateGravity", needs_debuff: false, exclusive_tag2: true, max_stack: 1 },
            OrbAffixDef { id: "GuiDaoBreakStealthDmgUp", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "GuiDaoBreakStealthCrit", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "GuiDaoPerfectDodgeEndCooldown", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "GuiDaoEasierPerfectDodge", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "GuiDaoPerfectDodgeExplode", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "GuiDaoPerfectDodgeAfterKill", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
        ],
    },
    RealmPool {
        orb_type: "YuDao",
        major_id: "YuDaoApplyEffectOnAttack",
        major_needs_debuff: true,
        minors: &[
            OrbAffixDef { id: "YuDaoEffectExplode", needs_debuff: true, exclusive_tag2: true, max_stack: 1 },
            OrbAffixDef { id: "YuDaoRaiseDamageByStack", needs_debuff: true, exclusive_tag2: true, max_stack: 1 },
            OrbAffixDef { id: "YuDaoAttackOnEffectedExtraDmg", needs_debuff: true, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "YuDaoExtraEffectStack", needs_debuff: true, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "YuDaoExtraCritApplyEffect", needs_debuff: true, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "YuDaoApplyEffectOnEnterRoom", needs_debuff: true, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "YuDaoApplyToOthersOnAttack", needs_debuff: true, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "YuDaoApplyEffectOnTouchingOthers", needs_debuff: true, exclusive_tag2: false, max_stack: 1 },
        ],
    },
    RealmPool {
        orb_type: "XiuLuoDao",
        major_id: "XiuLuoDaoLowerHealthDmgUp",
        major_needs_debuff: false,
        minors: &[
            OrbAffixDef { id: "XiuLuoDaoHealthRegenToDmg", needs_debuff: false, exclusive_tag2: true, max_stack: 1 },
            OrbAffixDef { id: "XiuLuoDaoLostHealthToExtraShield", needs_debuff: false, exclusive_tag2: true, max_stack: 1 },
            OrbAffixDef { id: "XiuLuoDaoHalfHealthTyrant", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "XiuLuoDaoLowerHealthAttackSpeedUp", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "XiuLuoDaoLowerHealthCritChanceUp", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "XiuLuoDaoLostHealthExtraDmg", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "XiuLuoDaoBattleGhost", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "XiuLuoDaoRespawnGetEnrage", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
        ],
    },
    RealmPool {
        orb_type: "TianRenDao",
        major_id: "TianRenDaoExtraLife",
        major_needs_debuff: false,
        minors: &[
            OrbAffixDef { id: "TianRenDaoThunderClap", needs_debuff: false, exclusive_tag2: true, max_stack: 1 },
            OrbAffixDef { id: "TianRenDaoTempIncreaseShield", needs_debuff: false, exclusive_tag2: true, max_stack: 1 },
            OrbAffixDef { id: "TianRenDaoOnKillRegenHealthShield", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "TianRenDaoMoreDmgReduceMoreDmg", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "TianRenDaoPullEnemyAfterHit", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "TianRenDaoRespawnGetStronger", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "TianRenDaoDeductHealthFirst", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
            OrbAffixDef { id: "TianRenDaoPlayerTauntOnSkillHit", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
        ],
    },
];

/// High-value cross-realm affixes allowed as minor affixes on Karma (`Ye`) orbs.
const YE_HIGH_TIER_MINORS: &[OrbAffixDef] = &[
    // ExclusiveTag = 2 (at most 1 per Ye orb)
    OrbAffixDef { id: "GuiDaoEveryDodgeIsPerfect", needs_debuff: false, exclusive_tag2: true, max_stack: 1 },
    OrbAffixDef { id: "RenDaoFreePurchase", needs_debuff: false, exclusive_tag2: true, max_stack: 1 },
    OrbAffixDef { id: "RenDaoGoldToStats", needs_debuff: false, exclusive_tag2: true, max_stack: 1 },
    OrbAffixDef { id: "ShouDaoPercentageDamage", needs_debuff: false, exclusive_tag2: true, max_stack: 1 },
    OrbAffixDef { id: "ShouDaoPowerfulPet", needs_debuff: false, exclusive_tag2: true, max_stack: 1 },
    OrbAffixDef { id: "GuiDaoPerfectDodgeCreateGravity", needs_debuff: false, exclusive_tag2: true, max_stack: 1 },
    OrbAffixDef { id: "YuDaoEffectExplode", needs_debuff: true, exclusive_tag2: true, max_stack: 1 },
    OrbAffixDef { id: "YuDaoRaiseDamageByStack", needs_debuff: true, exclusive_tag2: true, max_stack: 1 },
    OrbAffixDef { id: "XiuLuoDaoHealthRegenToDmg", needs_debuff: false, exclusive_tag2: true, max_stack: 1 },
    OrbAffixDef { id: "XiuLuoDaoLostHealthToExtraShield", needs_debuff: false, exclusive_tag2: true, max_stack: 1 },
    OrbAffixDef { id: "TianRenDaoThunderClap", needs_debuff: false, exclusive_tag2: true, max_stack: 1 },
    OrbAffixDef { id: "TianRenDaoTempIncreaseShield", needs_debuff: false, exclusive_tag2: true, max_stack: 1 },
    // Powerful non-exclusive minors (including 6-realm majors valid as minors on Ye!)
    OrbAffixDef { id: "TianRenDaoExtraLife", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
    OrbAffixDef { id: "GuiDaoPerfectDodgeInvisible", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
    OrbAffixDef { id: "GuiDaoBreakStealthCrit", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
    OrbAffixDef { id: "GuiDaoBreakStealthDmgUp", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
    OrbAffixDef { id: "GuiDaoPerfectDodgeEndCooldown", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
    OrbAffixDef { id: "GuiDaoPerfectDodgeExplode", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
    OrbAffixDef { id: "GuiDaoEasierPerfectDodge", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
    OrbAffixDef { id: "XiuLuoDaoLowerHealthDmgUp", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
    OrbAffixDef { id: "XiuLuoDaoHalfHealthTyrant", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
    OrbAffixDef { id: "XiuLuoDaoLowerHealthAttackSpeedUp", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
    OrbAffixDef { id: "XiuLuoDaoLowerHealthCritChanceUp", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
    OrbAffixDef { id: "XiuLuoDaoBattleGhost", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
    OrbAffixDef { id: "TianRenDaoOnKillRegenHealthShield", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
    OrbAffixDef { id: "TianRenDaoMoreDmgReduceMoreDmg", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
    OrbAffixDef { id: "RenDaoGoldSpentDmgUp", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
    OrbAffixDef { id: "RenDaoExtraGoldOnKillBoss", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
    OrbAffixDef { id: "RenDaoUseGoldToRespawn", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
    OrbAffixDef { id: "ShouDaoGreyWolfCompanion", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
    OrbAffixDef { id: "ShouDaoHeroHealthToPetDmg", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
    OrbAffixDef { id: "ShouDaoPetTaunt", needs_debuff: false, exclusive_tag2: false, max_stack: 1 },
    OrbAffixDef { id: "YuDaoApplyEffectOnAttack", needs_debuff: true, exclusive_tag2: false, max_stack: 1 },
    OrbAffixDef { id: "YuDaoAttackOnEffectedExtraDmg", needs_debuff: true, exclusive_tag2: false, max_stack: 1 },
    OrbAffixDef { id: "YuDaoExtraCritApplyEffect", needs_debuff: true, exclusive_tag2: false, max_stack: 1 },
    OrbAffixDef { id: "YuDaoExtraEffectStack", needs_debuff: true, exclusive_tag2: false, max_stack: 1 },
];

fn deterministic_uuid(seed_idx: u32, salt: u32) -> String {
    // Deterministic RFC-4122 v4-formatted UUID (stable, collision-free, lowercase hex)
    let mut a = seed_idx.wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B);
    let mut b = (seed_idx ^ 0xA5A5_5A5A).wrapping_mul(0xC2B2_AE35) ^ salt.wrapping_mul(0x27D4_EB2F);
    let mut c = (seed_idx.wrapping_add(1337)).wrapping_mul(0x1656_67B1) ^ salt.wrapping_mul(0x9E37_79B1);
    let mut d = (seed_idx.wrapping_mul(0x2C1B_3C6D)).wrapping_add(salt ^ 0x517C_C1B7);
    a ^= a >> 16;
    b ^= b >> 15;
    c ^= c >> 13;
    d ^= d >> 16;
    let time_hi = ((b & 0x0FFF) | 0x4000) as u16;
    let clk_seq = (((c >> 16) & 0x3FFF) | 0x8000) as u16;
    format!(
        "{:08x}-{:04x}-{:04x}-{:04x}-{:04x}{:08x}",
        a,
        (b >> 16) as u16,
        time_hi,
        clk_seq,
        (c & 0xFFFF) as u16,
        d
    )
}

fn orb_signature(orb: &SixCycleOrbJson) -> String {
    let mut s = format!(
        "{}|{}|{}",
        orb.six_cycle_orb_type,
        orb.major_affix_data.id,
        orb.major_affix_data.data_string.as_deref().unwrap_or("")
    );
    let mut minors: Vec<String> = orb
        .minor_affix_datas
        .iter()
        .map(|m| format!("{}:{}", m.id, m.data_string.as_deref().unwrap_or("")))
        .collect();
    minors.sort();
    for m in minors {
        s.push('|');
        s.push_str(&m);
    }
    s
}

fn make_affix(def: &OrbAffixDef, debuff: &str) -> SixCycleOrbAffixJson {
    SixCycleOrbAffixJson {
        id: def.id.to_string(),
        data_string: if def.needs_debuff {
            Some(debuff.to_string())
        } else {
            None
        },
    }
}

/// Generates a curated, 100% game-legal catalog of 320 unique 4-minor-affix Six Realms Orbs:
/// - 140 Karma (`Ye`) Orbs (best cross-realm damage/dodge/revive/elemental/summon combinations)
/// - 180 Realm Orbs (30 each for RenDao, ShouDao, GuiDao, YuDao, XiuLuoDao, TianRenDao)
pub fn generate_curated_320_orbs() -> Vec<SixCycleOrbJson> {
    let mut out = Vec::with_capacity(MAX_SIX_CYCLE_ORBS);
    let mut seen_sigs: HashSet<String> = HashSet::with_capacity(MAX_SIX_CYCLE_ORBS * 2);
    let mut seq: u32 = 1;

    // 1. Curated 140 Karma (Ye) orbs: 12 exclusive-tag2 cores + strong cross-realm combos + generics
    let ye_excl: Vec<&OrbAffixDef> = YE_HIGH_TIER_MINORS.iter().filter(|a| a.exclusive_tag2).collect();
    let ye_normal: Vec<&OrbAffixDef> = YE_HIGH_TIER_MINORS.iter().filter(|a| !a.exclusive_tag2).collect();

    // First 20 god-roll Ye orbs (explicit meta builds covering DPS, Dodge, Boss-Melter, Tank, Pet, Elemental)
    let god_ye_builds: &[(&str, &str, &str, &str, &str)] = &[
        ("GuiDaoEveryDodgeIsPerfect", "GenericDmgUp", "GenericDmgUpToEliteAndBoss", "GenericDmgUp", "DefaultBurnDebuff"),
        ("GuiDaoEveryDodgeIsPerfect", "GuiDaoPerfectDodgeInvisible", "GuiDaoBreakStealthCrit", "GuiDaoBreakStealthDmgUp", "DefaultBurnDebuff"),
        ("GuiDaoEveryDodgeIsPerfect", "GuiDaoPerfectDodgeEndCooldown", "GenericDmgUp", "GenericCritDmgUp", "DefaultBurnDebuff"),
        ("TianRenDaoThunderClap", "TianRenDaoExtraLife", "GenericDmgUp", "GenericDmgUpToEliteAndBoss", "DefaultLightningDebuff"),
        ("XiuLuoDaoHealthRegenToDmg", "XiuLuoDaoLowerHealthDmgUp", "XiuLuoDaoHalfHealthTyrant", "GenericDmgUp", "DefaultBurnDebuff"),
        ("XiuLuoDaoLostHealthToExtraShield", "XiuLuoDaoLowerHealthDmgUp", "XiuLuoDaoLowerHealthAttackSpeedUp", "GenericDmgUpToEliteAndBoss", "DefaultBurnDebuff"),
        ("RenDaoFreePurchase", "RenDaoGoldSpentDmgUp", "GenericDmgUp", "GenericDmgUpToEliteAndBoss", "DefaultBurnDebuff"),
        ("RenDaoGoldToStats", "RenDaoExtraGoldOnKillBoss", "GenericDmgUp", "GenericCritDmgUp", "DefaultBurnDebuff"),
        ("ShouDaoPercentageDamage", "ShouDaoGreyWolfCompanion", "ShouDaoHeroHealthToPetDmg", "GenericDmgUp", "DefaultBrittleDebuff"),
        ("ShouDaoPowerfulPet", "ShouDaoGreyWolfCompanion", "ShouDaoPetTaunt", "GenericDmgUpToEliteAndBoss", "DefaultBrittleDebuff"),
        ("YuDaoEffectExplode", "YuDaoApplyEffectOnAttack", "YuDaoAttackOnEffectedExtraDmg", "GenericDmgUp", "DefaultBurnDebuff"),
        ("YuDaoEffectExplode", "YuDaoApplyEffectOnAttack", "YuDaoExtraCritApplyEffect", "GenericDmgUp", "DefaultLightningDebuff"),
        ("YuDaoEffectExplode", "YuDaoApplyEffectOnAttack", "YuDaoExtraEffectStack", "GenericDmgUp", "DefaultPoisonDebuff"),
        ("YuDaoRaiseDamageByStack", "YuDaoApplyEffectOnAttack", "YuDaoExtraEffectStack", "GenericDmgUpToEliteAndBoss", "DefaultChillDebuff"),
        ("YuDaoRaiseDamageByStack", "YuDaoApplyEffectOnAttack", "YuDaoAttackOnEffectedExtraDmg", "GenericCritDmgUp", "DefaultBrittleDebuff"),
        ("TianRenDaoTempIncreaseShield", "TianRenDaoOnKillRegenHealthShield", "TianRenDaoMoreDmgReduceMoreDmg", "GenericDmgUp", "DefaultBurnDebuff"),
        ("GuiDaoPerfectDodgeCreateGravity", "GuiDaoPerfectDodgeExplode", "GuiDaoPerfectDodgeEndCooldown", "GenericDmgUp", "DefaultBurnDebuff"),
        ("GuiDaoEveryDodgeIsPerfect", "TianRenDaoExtraLife", "XiuLuoDaoHalfHealthTyrant", "GenericDmgUp", "DefaultBurnDebuff"),
        ("TianRenDaoThunderClap", "GenericDmgUp", "GenericCritDmgUp", "GenericCritDmgUp", "DefaultLightningDebuff"),
        ("XiuLuoDaoHealthRegenToDmg", "TianRenDaoOnKillRegenHealthShield", "GenericDmgUp", "GenericDmgUp", "DefaultBurnDebuff"),
    ];

    let find_def = |id: &str| -> OrbAffixDef {
        for a in YE_HIGH_TIER_MINORS.iter().chain(GENERIC_MINORS.iter()) {
            if a.id == id {
                return *a;
            }
        }
        GENERIC_MINORS[0]
    };

    for &(m1, m2, m3, m4, debuff) in god_ye_builds {
        let orb = SixCycleOrbJson {
            guid: deterministic_uuid(seq, 0x3900_0001),
            six_cycle_orb_type: "Ye".to_string(),
            major_affix_data: SixCycleOrbAffixJson {
                id: "YeFillerMainAffix".to_string(),
                data_string: None,
            },
            minor_affix_datas: vec![
                make_affix(&find_def(m1), debuff),
                make_affix(&find_def(m2), debuff),
                make_affix(&find_def(m3), debuff),
                make_affix(&find_def(m4), debuff),
            ],
            has_read: true,
            is_marked: false,
        };
        let sig = orb_signature(&orb);
        if seen_sigs.insert(sig) {
            out.push(orb);
            seq += 1;
        }
    }

    // Fill remaining Ye orbs up to 140 unique high-synergy combinations
    let mut attempt: usize = 0;
    while out.len() < 140 && attempt < 5000 {
        let e = ye_excl[attempt % ye_excl.len()];
        let n1 = ye_normal[(attempt * 3 + attempt / ye_excl.len()) % ye_normal.len()];
        let n2 = ye_normal[(attempt * 5 + 7) % ye_normal.len()];
        let g = &GENERIC_MINORS[(attempt * 2 + attempt / 7) % GENERIC_MINORS.len()];
        let debuff = YUDAO_DEBUFFS[attempt % YUDAO_DEBUFFS.len()];
        attempt += 1;

        if n1.id == n2.id {
            continue;
        }
        let minors = vec![
            make_affix(e, debuff),
            make_affix(n1, debuff),
            make_affix(n2, debuff),
            make_affix(g, debuff),
        ];
        let orb = SixCycleOrbJson {
            guid: deterministic_uuid(seq, 0x3900_0002),
            six_cycle_orb_type: "Ye".to_string(),
            major_affix_data: SixCycleOrbAffixJson {
                id: "YeFillerMainAffix".to_string(),
                data_string: None,
            },
            minor_affix_datas: minors,
            has_read: true,
            is_marked: false,
        };
        let sig = orb_signature(&orb);
        if seen_sigs.insert(sig) {
            out.push(orb);
            seq += 1;
        }
    }

    // 2. 6 main realms x 30 unique 4-minor orbs each = 180 orbs (total 140 + 180 = 320!)
    for (r_idx, pool) in REALM_POOLS.iter().enumerate() {
        let target_total = out.len() + 30;
        let excl_pool: Vec<&OrbAffixDef> = pool.minors.iter().filter(|m| m.exclusive_tag2).collect();
        let norm_pool: Vec<&OrbAffixDef> = pool.minors.iter().filter(|m| !m.exclusive_tag2).collect();
        let mut a_idx: usize = 0;
        while out.len() < target_total && a_idx < 3000 {
            let debuff = YUDAO_DEBUFFS[(a_idx + r_idx) % YUDAO_DEBUFFS.len()];
            let e = excl_pool[a_idx % excl_pool.len()];
            let n1 = norm_pool[(a_idx / 2) % norm_pool.len()];
            let n2 = norm_pool[(a_idx / 2 + 1 + (a_idx % (norm_pool.len() - 1))) % norm_pool.len()];
            let fourth_is_norm = (a_idx % 3) == 0;
            let fourth = if fourth_is_norm {
                let n3 = norm_pool[(a_idx + 3) % norm_pool.len()];
                if n3.id == n1.id || n3.id == n2.id {
                    &GENERIC_MINORS[a_idx % GENERIC_MINORS.len()]
                } else {
                    n3
                }
            } else {
                &GENERIC_MINORS[(a_idx + r_idx) % GENERIC_MINORS.len()]
            };
            a_idx += 1;

            if n1.id == n2.id {
                continue;
            }
            let orb = SixCycleOrbJson {
                guid: deterministic_uuid(seq, 0x3900_0010 + r_idx as u32),
                six_cycle_orb_type: pool.orb_type.to_string(),
                major_affix_data: SixCycleOrbAffixJson {
                    id: pool.major_id.to_string(),
                    data_string: if pool.major_needs_debuff {
                        Some(debuff.to_string())
                    } else {
                        None
                    },
                },
                minor_affix_datas: vec![
                    make_affix(e, debuff),
                    make_affix(n1, debuff),
                    make_affix(n2, debuff),
                    make_affix(fourth, debuff),
                ],
                has_read: true,
                is_marked: false,
            };
            let sig = orb_signature(&orb);
            if seen_sigs.insert(sig) {
                out.push(orb);
                seq += 1;
            }
        }
    }

    out.truncate(MAX_SIX_CYCLE_ORBS);
    out
}

/// Fills `SixCycleOrbData` up to 320 unique 4-minor orbs while preserving equipped & marked orbs.
/// Returns `(added_count, final_total_count)`.
pub fn fill_six_cycle_orbs(session: &mut OwlSession, replace_unmarked: bool) -> OwlResult<(usize, usize)> {
    let mut orb_dict = session
        .read_nrbf_dict("SixCycleOrbData")
        .unwrap_or_else(|_| NrbfDict::new(NrbfDictKind::StringString));

    let mut equipped_dict = session
        .read_nrbf_dict("EquippedSixCycleOrbData")
        .unwrap_or_else(|_| NrbfDict::new(NrbfDictKind::StringString));

    let equipped_guids: HashSet<String> = equipped_dict
        .entries
        .iter()
        .filter(|e| !e.value.is_empty())
        .map(|e| e.value.clone())
        .collect();

    let mut kept_entries = Vec::new();
    let mut existing_sigs: HashSet<String> = HashSet::new();
    let mut existing_guids: HashSet<String> = HashSet::new();

    for e in &orb_dict.entries {
        if let Ok(parsed) = serde_json::from_str::<SixCycleOrbJson>(&e.value) {
            let keep = !replace_unmarked
                || parsed.is_marked
                || equipped_guids.contains(&parsed.guid)
                || equipped_guids.contains(&e.key);
            if keep {
                existing_sigs.insert(orb_signature(&parsed));
                existing_guids.insert(e.key.clone());
                kept_entries.push(e.clone());
            }
        }
    }

    let curated = generate_curated_320_orbs();
    let best_ye_guid = curated
        .first()
        .map(|o| o.guid.clone())
        .unwrap_or_default();

    let mut added = 0usize;
    let mut first_available_guid: Option<String> = kept_entries.first().map(|e| e.key.clone());

    for orb in curated {
        if kept_entries.len() >= MAX_SIX_CYCLE_ORBS {
            break;
        }
        let sig = orb_signature(&orb);
        if existing_sigs.contains(&sig) || existing_guids.contains(&orb.guid) {
            continue;
        }
        let json = serde_json::to_string(&orb).map_err(|e| OwlError::Json(e.to_string()))?;
        if first_available_guid.is_none() {
            first_available_guid = Some(orb.guid.clone());
        }
        kept_entries.push(crate::nrbf::NrbfEntry {
            key: orb.guid.clone(),
            value: json,
        });
        existing_sigs.insert(sig);
        existing_guids.insert(orb.guid);
        added += 1;
    }

    orb_dict.entries = kept_entries;
    orb_dict.version = orb_dict.version.saturating_add(1);
    let total = orb_dict.entries.len();
    session.write_nrbf_dict("SixCycleOrbData", &orb_dict)?;

    // Ensure every playable hero has an equipped orb if currently empty
    let default_equip = if existing_guids.contains(&best_ye_guid) {
        best_ye_guid
    } else {
        first_available_guid.unwrap_or_default()
    };
    if !default_equip.is_empty() {
        let mut eq_changed = false;
        for &(body, _, _, _) in crate::dictionary::PLAYABLE_HEROES {
            let cur = equipped_dict.get(body).unwrap_or("");
            if cur.is_empty() || !existing_guids.contains(cur) {
                equipped_dict.set(body, default_equip.clone());
                eq_changed = true;
            }
        }
        if eq_changed {
            session.write_nrbf_dict("EquippedSixCycleOrbData", &equipped_dict)?;
        }
    }

    // Mark compensation & dedup flags so game keeps all 320 orbs intact + ensure safe orb tickets
    let _ = session.batch_patch_nrbf(
        "SixCycleOrb",
        &[
            ("SixCyclePowerToSixCycleOrbCompensated".into(), "1".into()),
            ("OrbRefineTicketCount".into(), "200".into()),
            ("ESROrbUpgradeTicketCount".into(), "200".into()),
        ],
        false,
        Some(NrbfDictKind::StringEncryptValue),
    );
    let _ = session.patch_nrbf_entry(
        "Config",
        "ShouldDeleteAllSameBall_20241105",
        "1",
        Some(NrbfDictKind::StringEncryptValue),
    );

    Ok((added, total))
}

// =========================================================================
// 184+ Lv.5 Rainbow Realmsouls (ExclusiveSixRealmBallSave) for all 46 Heroes
// =========================================================================

pub struct HeroEsrProfile {
    pub body_name: &'static str,
    /// 1 = Asura, 2 = Naga, 3 = Mythic
    pub camp: u8,
    pub affixes: &'static [&'static str],
    pub perks: &'static [&'static str],
}

/// Verified `SkillAffixVariableConfig.xlsx` generic variables & exact `IncRate` values.
const SIMPLE_STAT_VARS: &[(&str, f64)] = &[
    ("DamageRate", 0.2),
    ("AreaRate", 0.5),
    ("DurationRate", 0.5),
    ("DistanceRate", 0.5),
    ("BuffRate", 0.5),
    ("ChanceRate", 0.5),
    ("CostReduceRate", -0.25),
    ("ProjectileSpeedRate", 0.5),
    ("ProjectileSizeRate", 0.5),
];

/// Verified Camp-4 property affixes (MaxStackable = 2) for Naga & Mythic heroes.
const CAMP4_PROPERTY_AFFIXES: &[&str] = &[
    "PropertyDamageUp",
    "PropertyAttackSpeedUp",
    "PropertyCritDamageUp",
    "PropertyShieldUp",
    "PropertyMaxHealthUp",
    "PropertyMoveSpeedUp",
];

/// Complete verified ESR Affix & Skill Perk profiles for all 46 playable heroes in v3.9.0.
pub const HERO_ESR_PROFILES: &[HeroEsrProfile] = &[
    HeroEsrProfile {
        body_name: "hero_quanhuying",
        camp: 1,
        affixes: &["AntiStiffDuringSkill", "SkillOnKillShockWave", "QuanhuyingHupuziDmgUp", "QuanhuyingHuanyingQuicken", "QuanhuyingFasterLeiCha", "ComboAttackCritAfterDodge"],
        perks: &["QuanHupuziCombo", "QuanHeavyHupuzi", "QuanShadowDodge", "QuanExtraShadow", "QuanSuckLeicha", "QuanExtraPoMo", "QuanBreakGround", "QuanShadowKao"],
    },
    HeroEsrProfile {
        body_name: "hero_seebee",
        camp: 1,
        affixes: &["AntiStiffDuringSkill", "DmgUpToFullHealthEnemy", "SeebeeOneSlashDmgUp", "SeebeeQiefanBreakArmor", "SeebeeThunderComboOnKillSplashDmg", "ComboAttackCritAfterDodge"],
        perks: &["SeebeeSakuraSlash", "SeebeeMoreOneSlash", "SeebeeBleedOneSlash", "SeebeeCounterAirSlash", "SeebeeAutoCounter", "SeebeeStrongerCounter", "SeebeeBigAirSlash"],
    },
    HeroEsrProfile {
        body_name: "hero_sakari",
        camp: 1,
        affixes: &["SkillOnKillShockWave", "DmgUpToFullHealthEnemy", "SakariCounterPunchDmgUp", "SakariHoldBreathOnKillHeal", "SakariHoldBreathStackDmg", "ComboAttackCritAfterDodge"],
        perks: &["SakariWind", "SakariBreathe", "SakariSelfHurt", "SakariHurricane", "SakariSwing", "SakariCombination"],
    },
    HeroEsrProfile {
        body_name: "hero_akaisha",
        camp: 1,
        affixes: &["AntiStiffDuringSkill", "OnHitChaosDmgUp", "AkaishaWhiskeyDmgUp", "AkaishaThunderComboCDDown", "AkaishaArrowRainCDDown", "ComboAttackCritAfterDodge"],
        perks: &["AkaishaMoveRain", "AkaishaSpeedy", "AkaishaHeavyRain", "AkaishaWindArrow", "AkaishaStrongerExplode", "AkaishaJumpingElf", "AkaishaElfMark", "AkaishaBuffingElf", "AkaishaBarrage"],
    },
    HeroEsrProfile {
        body_name: "hero_olivia",
        camp: 1,
        affixes: &["OliviaThreeHitMissle", "OliviaRegenGear", "OliviaTurretThreeHitMissle", "OliviaFishOnKillDropGear", "OliviaOverGearHeal", "ComboAttackCritAfterDodge"],
        perks: &["OliMoreTurret", "OliMoreAeroBat", "OliMechMoreMissle", "OliMechPierceBullet"],
    },
    HeroEsrProfile {
        body_name: "hero_gangdan",
        camp: 1,
        affixes: &["AntiStiffDuringSkill", "TyrantRegenHealth", "GangdanHolyLightBreakArmor", "GangdanHeavyStrikeDmgUp", "GangdanAngelLightMissle", "ComboAttackCritAfterDodge"],
        perks: &["GangdanShieldStun", "GangdanShieldChargePower", "GangdanCombatShield", "GangdanStrongerZone", "GangdanLightBlessing", "GangdanLevelUpHammer", "GangdanRechargeHammer", "GangdanLightDamageUp", "GangdanDoubleAngel", "GangdanAngelAttackSpeed"],
    },
    HeroEsrProfile {
        body_name: "hero_katherine",
        camp: 1,
        affixes: &["AntiStiffDuringSkill", "ImmuneBurnFreeze", "KatherineFireComboAddFireCircle", "KatherineFireBallDmgUp", "KatherineIceStormHitLowerOtherCD", "ComboAttackCritAfterDodge"],
        perks: &["KatherineLastingFireBall", "KatherineCritIce", "KatherineMoreLightning", "KatherineMoreFire", "KatherineMoreIce", "KatherineFastIce"],
    },
    HeroEsrProfile {
        body_name: "hero_hannah",
        camp: 1,
        affixes: &["AntiStiffDuringSkill", "DmgUpToFullHealthEnemy", "ExtraDmgOnBleedEnemy", "ComboAttackHugeDmgOnLowHealthEnemy", "AntiStiffDuringComboAttack", "ComboAttackCritAfterDodge"],
        perks: &["HannahInstantShot", "HannahMoreAmmo", "HannahSharpenedAmmo", "HannahFineBullet", "HannahContinuousFire"],
    },
    HeroEsrProfile {
        body_name: "hero_hillding",
        camp: 1,
        affixes: &["AntiStiffDuringSkill", "HilldingKickDmgUp", "HilldingHeavyComboOnKillSplashDmg", "HilldingRageBurntExplodeOnHitEnemy", "ComboAttackCritAfterDodge"],
        perks: &["HilldingMoreFood", "HilldingPhantomFood", "HilldingEasyAnger", "HilldingRecoverRage", "HilldingHurricane"],
    },
    HeroEsrProfile {
        body_name: "hero_penhaligon",
        camp: 1,
        affixes: &["AntiStiffDuringComboAttack", "PenhaligonArtilleryOnKillCDRefresh", "PenhaligonChargeOnKillSplashDmg", "PenhaligonVulnerableDebuffDmgUp", "PenhaligonComboBuffBreakArmor", "ComboAttackCritAfterDodge"],
        perks: &["PenhaligonMoreSoldier", "PenhaligonMoreCannon", "PenhaligonStrongRush", "PenhaligonAddShell", "PenhaligonMoreBullet", "PenhaligonCopy"],
    },
    HeroEsrProfile {
        body_name: "hero_hayfa",
        camp: 1,
        affixes: &["AntiStiffDuringComboAttack", "ExtraDmgOnPoisonedToxinedEnemy", "ImmunePoisonToxin", "HayfaShadowAttackDmgUp", "HayfaServentOnKillRechargeDagger", "ComboAttackCritAfterDodge"],
        perks: &["HayfaMarkedDagger", "HayfaRefinedPoison", "HayfaRecoverDagger", "HayfaExtraKick"],
    },
    HeroEsrProfile {
        body_name: "hero_xuanshe",
        camp: 2,
        affixes: &["AntiStiffDuringSkill", "OnHitLowHealthEnemyDmgUp", "XuansheWearHeartDmgUp", "XuansheWearHeartOnKillSplashDmg", "XuansheWearHeartHitLowerOtherCD", "ComboAttackCritAfterDodge", "PropertyAttackSpeedUp", "PropertyCritDamageUp", "PropertyMaxHealthUp", "PropertyShieldUp", "PropertyDamageUp", "PropertyMoveSpeedUp"],
        perks: &[],
    },
    HeroEsrProfile {
        body_name: "hero_heyao",
        camp: 2,
        affixes: &["ComboAttackHugeDmgOnLowHealthEnemy", "OnComboKillRegenShield", "AntiStiffDuringComboAttack", "HeyaoFireDmgUp", "HeyaoShoutOnKillCDRefresh", "ComboAttackCritAfterDodge", "PropertyAttackSpeedUp", "PropertyCritDamageUp", "PropertyMaxHealthUp", "PropertyShieldUp", "PropertyDamageUp", "PropertyMoveSpeedUp"],
        perks: &[],
    },
    HeroEsrProfile {
        body_name: "hero_aimi",
        camp: 2,
        affixes: &["AntiStiffDuringComboAttack", "AimiHolyDefenceDmgUp", "AimiHolyDefenceLightMissile", "AimiOathLightMissile", "AimiOathHitLowerOtherCD", "ComboAttackCritAfterDodge", "PropertyAttackSpeedUp", "PropertyCritDamageUp", "PropertyMaxHealthUp", "PropertyShieldUp", "PropertyDamageUp", "PropertyMoveSpeedUp"],
        perks: &[],
    },
    HeroEsrProfile {
        body_name: "hero_uliana",
        camp: 2,
        affixes: &["OnHitLowHealthEnemyDmgUp", "ImmuneBurnFreeze", "UlianaDanceDmgUp", "UlianaIceExplodeOnKillSplashDmg", "UlianaExplosionDmgUp", "ComboAttackCritAfterDodge", "PropertyAttackSpeedUp", "PropertyCritDamageUp", "PropertyMaxHealthUp", "PropertyShieldUp", "PropertyDamageUp", "PropertyMoveSpeedUp"],
        perks: &[],
    },
    HeroEsrProfile {
        body_name: "hero_annice",
        camp: 2,
        affixes: &["AntiStiffDuringSkill", "OnHitLowHealthEnemyDmgUp", "AnniceStarHigherShieldDmgUp", "AnniceAttackOnKillSplashDmg", "AnniceMoonDmgUp", "ComboAttackCritAfterDodge", "PropertyAttackSpeedUp", "PropertyCritDamageUp", "PropertyMaxHealthUp", "PropertyShieldUp", "PropertyDamageUp", "PropertyMoveSpeedUp"],
        perks: &[],
    },
    HeroEsrProfile {
        body_name: "hero_ruthven",
        camp: 2,
        affixes: &["ExtraDmgOnBleedEnemy", "OnHitLowHealthEnemyDmgUp", "RuthvenRengeOnKillSplashDmg", "RuthvenTortureOnKillBloodSlash", "RuthvenTortureDmgUp", "ComboAttackCritAfterDodge", "PropertyAttackSpeedUp", "PropertyCritDamageUp", "PropertyMaxHealthUp", "PropertyShieldUp", "PropertyDamageUp", "PropertyMoveSpeedUp"],
        perks: &[],
    },
    HeroEsrProfile {
        body_name: "hero_anibella",
        camp: 1,
        affixes: &["ImmuneBurnFreeze", "AnibellaMarkOnKillCDRefresh", "AnibellaPetExtraDmgOnBurntEnemy", "AnibellaFireComboAddFireCircle", "AnibellaCommandDmgUpOnBurntEnemy", "ComboAttackCritAfterDodge"],
        perks: &["AnibellaPetMoreHp", "AnibellaGodBlink", "AnibellaGodAnger"],
    },
    HeroEsrProfile {
        body_name: "hero_adira",
        camp: 1,
        affixes: &["DmgUpToFullHealthEnemy", "AdiraDownSlashDmgUp", "AdiraUpSlashLowerDmgAndMoveSpd", "AdiraWhirlwindSlashAddAirSlash", "AdiraBackStepSlashAddBreakArmor", "ComboAttackCritAfterDodge"],
        perks: &["AdiraKillHeal", "AdiraAtkSpdToDmgUp", "AdiraPowerAttackDmgUp", "AdiraDmgReducedSkillCast"],
    },
    HeroEsrProfile {
        body_name: "hero_yangkyi",
        camp: 1,
        affixes: &["YangkyiAddDmgOnMarked", "YangkyiSkill3DmgUp", "YangkyiSkill1ArmorBreak", "YangkyiStackAddDmgDebuff", "YangkyiDoubleAbsorbStack", "ComboAttackCritAfterDodge"],
        perks: &["YangkyiReduceNeedStack", "YangkyiExplosiveMark", "YangkyiBuffSpecialAttack", "YangkyiSkill2Refresh", "YangkyiSkill3RefreshOnKill", "YangkyiSkill1Curse"],
    },
    HeroEsrProfile {
        body_name: "hero_youzi",
        camp: 1,
        affixes: &["OnHitLowHealthEnemyDmgUp", "ImmuneBurnFreeze", "YouziMachineGunWithAtkSpd", "YouziArmorBreakPillar", "YouziMissileDmgUpOnBurntEnemy", "ComboAttackCritAfterDodge"],
        perks: &["YouziQuickerReleaseHeat", "YouziMoreOverHeatBar", "YouziSetFireOnMachineGunHit", "YouziTurboMachineGun", "YouziMissileAddDamageToOnFire", "YouziMissileOverHeatSpreadFire", "YouziMissileTriggerPillarEffect", "YouziPillarBundleShot"],
    },
    HeroEsrProfile {
        body_name: "hero_yufeng",
        camp: 1,
        affixes: &["AntiStiffDuringSkill", "DmgUpToFullHealthEnemy", "YufengPride", "YufengBreak", "YufengDestroy", "ComboAttackCritAfterDodge"],
        perks: &[],
    },
    HeroEsrProfile {
        body_name: "hero_wufei",
        camp: 1,
        affixes: &["AntiStiffDuringSkill", "OnHitLowHealthEnemyDmgUp", "WufeiCritBlade", "WufeiBladeCatcher", "WufeiFocusedArrowChip", "ComboAttackCritAfterDodge"],
        perks: &["WufeiMultiKickBlade", "WufeiAddCritChanceToDmg", "WufeiMoreArrowChip", "WufeiBladeBleedOnMark"],
    },
    HeroEsrProfile {
        body_name: "hero_bunny",
        camp: 1,
        affixes: &["OnHitLowHealthEnemyDmgUp", "AntiStiffDuringComboAttack", "BunnyGetEnergyOnKill", "BunnyHammerChase", "BunnyCritAfterSkill3", "ComboAttackCritAfterDodge"],
        perks: &["BunnyAirAtkToBlast", "BunnySkillChargeEnergy", "BunnyFasterSkill2", "BunnyBlastTwice"],
    },
    HeroEsrProfile {
        body_name: "hero_qifeng",
        camp: 1,
        affixes: &["AntiStiffDuringSkill", "OnHitLowHealthEnemyDmgUp", "AntiStiffDuringComboAttack", "AnibellaFireComboAddFireCircle", "QifengEsrID2", "QifengEsrID3", "ComboAttackCritAfterDodge"],
        perks: &["QifengSkillPerkID2", "QifengSkillPerkID3", "QifengSkillPerkID5", "QifengSkillPerkID7"],
    },
    HeroEsrProfile {
        body_name: "hero_linxiao",
        camp: 1,
        affixes: &["AntiStiffDuringSkill", "OnHitLowHealthEnemyDmgUp", "LinxiaoSkill1LightningChain", "LinxiaoSkill2AddLightningBuff", "LinxiaoSkill3GroundSpearFreqUp", "ComboAttackCritAfterDodge"],
        perks: &["LinxiaoSkill1DmgBuff", "LinxiaoSkill2DmgBuff", "LinxiaoSkill3DmgBuff", "LinxiaoSkill2HitSpawnLightning"],
    },
    HeroEsrProfile {
        body_name: "hero_feiyu",
        camp: 1,
        affixes: &["AntiStiffDuringSkill", "AntiStiffDuringComboAttack", "FeiyuGroundDmgUp", "FeiyuWoodBindAll", "FeiyuWaterTyrant", "ComboAttackCritAfterDodge"],
        perks: &["FeiyuWaterIceDmgUp", "FeiyuGroundThunderDmgUp", "FeiyuWoodFireDmgUp", "FeiyuWoodExtraRelease", "FeiyuWaterCDReduction"],
    },
    HeroEsrProfile {
        body_name: "hero_hualing",
        camp: 1,
        affixes: &["OnHitLowHealthEnemyDmgUp", "ConsecutiveAttackUp", "HualingFullChargeSkillAlsoGetMomentum", "HualingGainShieldOnKill", "HualingStrongFullMomentumSkill", "ComboAttackCritAfterDodge"],
        perks: &["HualingSkill3ExtraHit", "HualingBrittledGetMoreDmg", "HualingSkill2AddShield"],
    },
    HeroEsrProfile {
        body_name: "hero_rana",
        camp: 1,
        affixes: &["AntiStiffDuringSkill", "RanaRegenShieldOnPhantomAttack", "RanaAddDebuffOnPhantomAttack", "RanaPhantomExtraCritRateOnAttack", "RanaAddComboDamageRatePerPhantom", "ComboAttackCritAfterDodge"],
        perks: &["RanaPhantomAddDamage", "RanaPhantomAddLifetime", "RanaAddPhantomReleaseCount", "RanaHealOnPhantomHitEnemy"],
    },
    HeroEsrProfile {
        body_name: "hero_erdene",
        camp: 2,
        affixes: &["AntiStiffDuringSkill", "OnHitLowHealthEnemyDmgUp", "ErdeneAutoShootFeather", "ErdeneSkill1HigherFreq", "ErdeneMarkOnEnterRoom", "ComboAttackCritAfterDodge", "PropertyAttackSpeedUp", "PropertyCritDamageUp", "PropertyMaxHealthUp", "PropertyShieldUp", "PropertyDamageUp", "PropertyMoveSpeedUp"],
        perks: &[],
    },
    HeroEsrProfile {
        body_name: "hero_dragon",
        camp: 1,
        affixes: &["OnHitLowHealthEnemyDmgUp", "ConsecutiveAttackUp", "DragonBuffSkillAfterExitSwim", "DragonExtraWave", "DragonWaveAttackDmgUp", "ComboAttackCritAfterDodge"],
        perks: &["DragonSwimmingGainShield"],
    },
    HeroEsrProfile {
        body_name: "hero_adeline",
        camp: 1,
        affixes: &["AntiStiffDuringSkill", "OnHitLowHealthEnemyDmgUp", "AdelineRecoverSanityOnSkillHit", "AdelineStrengthenSpecialCast", "AdelineRefreshOtherSkillCountdownOnSpecialCast", "ComboAttackCritAfterDodge"],
        perks: &["AdelineChanceRecoverCountdown", "AdelineEnhanceHolyCast", "AdelineEnhanceWickedCastMode"],
    },
    HeroEsrProfile {
        body_name: "hero_alessia",
        camp: 1,
        affixes: &["DmgUpToFullHealthEnemy", "OnHitLowHealthEnemyDmgUp", "AlessiaExtraCritRate", "AlessiaSkill2BlockFrontDamage", "AlessiaAddComboCountOnMakeDamage", "ComboAttackCritAfterDodge"],
        perks: &["AlessiaHolyShield", "AlessiaSkill2ChargeEnhance", "AlessiaReduceComboCountLoss", "AlessiaHaloAttack", "AlessiaSkill1ExtraHit"],
    },
    HeroEsrProfile {
        body_name: "hero_clara",
        camp: 1,
        affixes: &["AntiStiffDuringSkill", "ConsecutiveAttackUp", "ClaraAnotherWaveDamageOnKillEnemy", "ClaraWaveDmgUpByHp", "ClaraMoreWaveDamageOnReleaseSkill", "ComboAttackCritAfterDodge"],
        perks: &["ClaraSkill1MoreWaveDamage", "ClaraSkill2EasyPerfectDodge"],
    },
    HeroEsrProfile {
        body_name: "hero_vesper",
        camp: 1,
        affixes: &["DmgUpToFullHealthEnemy", "ExtraDmgOnBleedEnemy", "ConsecutiveAttackUp", "VesperInfinitePrey", "VesperExtraSkillPreyEffect", "VesperAwakenRampage", "ComboAttackCritAfterDodge"],
        perks: &["VesperRavenSoulAttackRecoverHealth", "VesperSkill2ExtraTrueDamageRate", "VesperSkill1ExtraAttackCount", "VesperSelectMorePrey", "VesperPreyFrenzy", "VesperAwakenSkillDmg"],
    },
    HeroEsrProfile {
        body_name: "hero_lionKnight",
        camp: 1,
        affixes: &["DmgUpToFullHealthEnemy", "TyrantDmgUp", "TyrantRegenHealth", "AntiStiffDuringComboAttack", "ConsecutiveAttackUp", "LionKnightGetBuffOnExecute", "LionKnightUniversalExecute", "LionKnightRefreshOnExecute", "ComboAttackCritAfterDodge"],
        perks: &["LionKnightSpeedUpCd", "LionKnightSkill1Execution", "LionKnightTyrantOnCast", "LionKnightSkill2MoreSpin", "LionKnightSkill2MoreDamage", "LionKnightSkill3MoreDamage", "LionKnightBloodInstinct"],
    },
    HeroEsrProfile {
        body_name: "hero_yoiko",
        camp: 1,
        affixes: &["DmgUpToFullHealthEnemy", "AntiStiffDuringComboAttack", "ConsecutiveAttackUp", "YoikoSwitchBladeBuffRecycle", "YoikoYinYangVanishSplit", "YoikoYinYangBuffDeathSplit", "ComboAttackCritAfterDodge"],
        perks: &["YoikoYinYangSplit", "YoikoRecoverYinYangBuff", "YoikoStrengthenBladeHeld", "YoikoAutoEternalYinYang", "YoikoTaijiSplit"],
    },
    HeroEsrProfile {
        body_name: "hero_dolly",
        camp: 2,
        affixes: &["OnHitLowHealthEnemyDmgUp", "ConsecutiveAttackUp", "DollyDroneDoNotBlockDamage", "DollyLevel2DroneLightningExplosion", "DollyDroneShieldShare", "ComboAttackCritAfterDodge", "PropertyAttackSpeedUp", "PropertyCritDamageUp", "PropertyMaxHealthUp", "PropertyShieldUp", "PropertyDamageUp", "PropertyMoveSpeedUp"],
        perks: &[],
    },
    HeroEsrProfile {
        body_name: "hero_ixchel",
        camp: 1,
        affixes: &["DmgUpToFullHealthEnemy", "AntiStiffDuringComboAttack", "ConsecutiveAttackUp", "IxchelStyle1PowerUp", "IxchelStyle2PowerUp", "IxchelStyle3PowerUp", "ComboAttackCritAfterDodge"],
        perks: &["IxchelNextSkillMoreDamage", "IxchelMoreAsToDmg", "IxchelMoreDotDamage", "IxchelNormalCastReduceCd2", "IxchelSkill3PowerUp"],
    },
    HeroEsrProfile {
        body_name: "hero_rosilia",
        camp: 1,
        affixes: &["DmgUpToFullHealthEnemy", "ComboAttackHugeDmgOnLowHealthEnemy", "AntiStiffDuringComboAttack", "RosiliaSnipeStackDamage", "RosiliaKillExtraCritRate", "RosiliaSnipeKillCountdownPush", "ComboAttackCritAfterDodge"],
        perks: &["RosiliaGhostBullet", "RosiliaSkill1ExtraCharge", "RosiliaSkill4ExtendedBattery", "RosiliaSkill3BombTriggerInheritDamage", "RosiliaSkill1MoreCritRate", "RosiliaVanishMark", "RosiliaSoulPrisma"],
    },
    HeroEsrProfile {
        body_name: "hero_feim",
        camp: 1,
        affixes: &["DmgUpToFullHealthEnemy", "ExtraDmgOnBleedEnemy", "OnHitLowHealthEnemyDmgUp", "ConsecutiveAttackUp", "FeimBleedDeathExplosionChain", "FeimReduceMagicEnergyPerCore", "FeimOverloadDurationExtend", "FeimBleedCountsForMagicEnergy", "ComboAttackCritAfterDodge"],
        perks: &["FeimDmgUpOnStunnedEnemy", "FeimBleedDamageUp", "FeimSkill1EmpoweredExtraSlash", "FeimBleedHeal", "FeimMaxMagicCoreUp", "FeimSkill2BleedConvertDamage"],
    },
    HeroEsrProfile {
        body_name: "hero_sawra",
        camp: 1,
        affixes: &["OnHitLowHealthEnemyDmgUp", "ConsecutiveAttackUp", "SawraExecuteChanceMaxHealthDamage", "SawraExecuteIgnoreGracePeriodLowerDamage", "SawraDamageUpOnLowHealth", "SawraGainMaxHealthOnExecuteKill", "ComboAttackCritAfterDodge"],
        perks: &["SawraExecuteMoreDamage", "SawraSkillCastProtection", "SawraRampageKillExplosion", "SawraWoundApplyProbabilityUp", "SawraWoundDealDamage"],
    },
    HeroEsrProfile {
        body_name: "hero_brunhild",
        camp: 3,
        affixes: &["TyrantDmgUp", "TyrantRegenHealth", "OnComboKillRegenShield", "ConsecutiveAttackUp", "BrunhildHolyAreaAttackSpeedUp", "BrunhildHolyStrikeHealOnHit", "BrunhildHolyLightDamageUp", "BrunhildHolySealJudgement", "ComboAttackCritAfterDodge", "PropertyAttackSpeedUp", "PropertyCritDamageUp", "PropertyMaxHealthUp", "PropertyShieldUp", "PropertyDamageUp", "PropertyMoveSpeedUp"],
        perks: &[],
    },
    HeroEsrProfile {
        body_name: "hero_selenis",
        camp: 1,
        affixes: &["DmgUpToFullHealthEnemy", "ExtraDmgOnBleedEnemy", "SelenisMoonBladeTriggerMark", "SelenisRewardPhaseExtend", "SelenisMarkShield", "SelenisMoonBladeSpecialization", "ComboAttackCritAfterDodge"],
        perks: &["SelenisNewMoonWorship", "SelenisFullMoonWorship", "SelenisMarkTriggerOtherCD", "SelenisExtraMoonBlade", "SelenisMirrorWaterMoon", "SelenisBlackMoonEvolution", "SelenisNewMoonJudgement", "SelenisMoonBladeBounce", "SelenisMoonDance"],
    },
    HeroEsrProfile {
        body_name: "hero_kilulu",
        camp: 1,
        affixes: &["DmgUpToFullHealthEnemy", "ComboAttackHugeDmgOnLowHealthEnemy", "KiluluDustExplodeMoreDamage", "KiluluDustDisappearReduceCd", "KiluluDodgeCanPurifyDust", "KiluluAddDustSpawnProb", "ComboAttackCritAfterDodge"],
        perks: &["KiluluSkill1QuickerBroom", "KiluluSkill3SplitMoreDust", "KiluluCreateSoulDust", "KiluluSkill1MoreDamageMoreDust", "KiluluMoreDustMoreExplodeDamage"],
    },
    HeroEsrProfile {
        body_name: "hero_licco",
        camp: 1,
        affixes: &["DmgUpToFullHealthEnemy", "OnHitLowHealthEnemyDmgUp", "AntiStiffDuringComboAttack", "LiccoFlattenEndBlast", "LiccoControlRefreshOtherSkill", "LiccoFlattenHitVulnerability", "ComboAttackCritAfterDodge"],
        perks: &["LiccoLaunchChanceUp", "LiccoFlattenLonger", "LiccoSkill1BlockReduceCd", "LiccoSkill1AbsorbMore", "LiccoSkill2Longer", "LiccoSkill2SpinDash", "LiccoSkill3TakeoffPop", "LiccoSkill3AirborneDamageUp"],
    },
];

fn make_perk_affix(perk_id: &str) -> EsrAffixJson {
    EsrAffixJson {
        affix_id_name: "GiveDefaultSkillAffix".to_string(),
        affix_unique_save_data_str: Some(format!(
            "{{\"perkID\":\"{perk_id}\",\"simpleStatOffset\":{{\"variableName\":\"DamageRate\",\"offsetValue\":0.0}}}}"
        )),
    }
}

fn make_simple_stat_affix(var_name: &str, offset_val: f64) -> EsrAffixJson {
    EsrAffixJson {
        affix_id_name: "GiveDefaultSkillAffix".to_string(),
        affix_unique_save_data_str: Some(format!(
            "{{\"perkID\":\"SimpleStatChange\",\"simpleStatOffset\":{{\"variableName\":\"{var_name}\",\"offsetValue\":{offset_val}}}}}"
        )),
    }
}

fn make_plain_esr_affix(id: &str) -> EsrAffixJson {
    EsrAffixJson {
        affix_id_name: id.to_string(),
        affix_unique_save_data_str: None,
    }
}

/// Builds 4 distinct, 100% config-legal Lv.5 Rainbow Realmsouls (5 affixes each) for a given hero.
fn build_4_lv5_esr_balls_for_hero(profile: &HeroEsrProfile, start_uid: i32, hero_already_equipped: bool) -> Vec<EsrBallJson> {
    let mut balls = Vec::with_capacity(TARGET_ESR_BALLS_PER_HERO);

    for variant in 0..TARGET_ESR_BALLS_PER_HERO {
        let mut affixes: Vec<EsrAffixJson> = Vec::with_capacity(5);
        let mut used_plain: HashSet<&str> = HashSet::new();

        if profile.camp == 1 {
            // Asura hero: blend hero-exclusive ESR affixes + exclusive SkillAffixPerks + SimpleStatChange
            // Variant 0: 3 hero exclusive affixes + 2 exclusive perks (or DamageRate/AreaRate if no perks)
            // Variant 1: 2 hero exclusive affixes + 2 different perks + DamageRate(+0.2)
            // Variant 2: 4 hero exclusive affixes + 1 top perk (or AreaRate)
            // Variant 3: 2 hero exclusive affixes + 1 perk + 2 SimpleStatChange (DamageRate & DurationRate/AreaRate)
            let excl_count = match variant {
                0 => 3,
                1 => 2,
                2 => 4,
                _ => 2,
            };
            let n_avail = profile.affixes.len();
            if n_avail > 0 {
                let offset = (variant * 2) % n_avail;
                for k in 0..n_avail {
                    if affixes.len() >= excl_count {
                        break;
                    }
                    let aid = profile.affixes[(offset + k) % n_avail];
                    if used_plain.insert(aid) {
                        affixes.push(make_plain_esr_affix(aid));
                    }
                }
            }

            // Add unique hero SkillAffixPerks (avoid duplicating perkID on the same ball)
            let mut used_perks: HashSet<&str> = HashSet::new();
            let perk_target = match variant {
                0 => 2,
                1 => 2,
                2 => 1,
                _ => 1,
            };
            let n_perks = profile.perks.len();
            if n_perks > 0 {
                let p_off = (variant * 2) % n_perks;
                for k in 0..n_perks {
                    if used_perks.len() >= perk_target || affixes.len() >= 5 {
                        break;
                    }
                    let pid = profile.perks[(p_off + k) % n_perks];
                    if used_perks.insert(pid) {
                        affixes.push(make_perk_affix(pid));
                    }
                }
            }

            // Fill remaining slots up to 5 with SimpleStatChange (valid for all Asura heroes)
            let mut s_idx = variant;
            while affixes.len() < 5 {
                let (vname, inc) = SIMPLE_STAT_VARS[s_idx % SIMPLE_STAT_VARS.len()];
                affixes.push(make_simple_stat_affix(vname, inc));
                s_idx += 1;
            }
        } else {
            // Camp 2 (Naga) or Camp 3 (Mythic): ONLY use Camp-0/2/3/4 affixes (NEVER GiveDefaultSkillAffix!)
            let non_prop: Vec<&str> = profile
                .affixes
                .iter()
                .copied()
                .filter(|a| !a.starts_with("Property"))
                .collect();
            let prop_pool: Vec<&str> = profile
                .affixes
                .iter()
                .copied()
                .filter(|a| a.starts_with("Property"))
                .collect();
            let props = if prop_pool.is_empty() {
                CAMP4_PROPERTY_AFFIXES
            } else {
                prop_pool.as_slice()
            };

            let excl_target = match variant {
                0 => 4,
                1 => 3,
                2 => 3,
                _ => 2,
            };
            if !non_prop.is_empty() {
                let off = (variant * 2) % non_prop.len();
                for k in 0..non_prop.len() {
                    if affixes.len() >= excl_target {
                        break;
                    }
                    let aid = non_prop[(off + k) % non_prop.len()];
                    if used_plain.insert(aid) {
                        affixes.push(make_plain_esr_affix(aid));
                    }
                }
            }
            // Fill remaining slots up to 5 with Camp-4 Property affixes (MaxStackable = 2)
            let mut prop_counts: BTreeMap<&str, usize> = BTreeMap::new();
            let mut p_idx = variant;
            while affixes.len() < 5 {
                let pid = props[p_idx % props.len()];
                let cnt = prop_counts.entry(pid).or_insert(0);
                if *cnt < 2 {
                    *cnt += 1;
                    affixes.push(make_plain_esr_affix(pid));
                }
                p_idx += 1;
            }
        }

        // flagValues: bit0=equipped(1), bit1=hasRead(2), bit2=isMarked(4)
        let flags = if variant == 0 && !hero_already_equipped {
            3 // equipped + hasRead
        } else {
            2 // hasRead
        };

        balls.push(EsrBallJson {
            for_hero_body: profile.body_name.to_string(),
            unique_id: start_uid + variant as i32,
            flag_values: flags,
            ball_level: MAX_ESR_BALL_LEVEL,
            affix_data: affixes,
        });
    }

    balls
}

/// Fills `ExclusiveSixRealmBallSave` so every one of the 46 playable heroes has at least
/// 4 Lv.5 Rainbow Realmsouls (184+ total), preserving all existing equipped/marked/Lv.5 balls
/// and syncing `AccountESRSeedInfo.previousEsrBallID` inside `ExclusiveSixRealmSeed`.
/// Returns `(added_count, final_total_count)`.
pub fn fill_184_esr_balls(session: &mut OwlSession) -> OwlResult<(usize, usize)> {
    let mut save_dict = session
        .read_nrbf_dict("ExclusiveSixRealmBallSave")
        .unwrap_or_else(|_| NrbfDict::new(NrbfDictKind::StringString));

    let mut max_uid: i32 = 0;
    let mut hero_equipped: HashSet<String> = HashSet::new();
    let mut hero_lv5_count: BTreeMap<String, usize> = BTreeMap::new();
    let mut kept_entries = Vec::new();

    for e in &save_dict.entries {
        if let Ok(mut parsed) = serde_json::from_str::<EsrBallJson>(&e.value) {
            if parsed.unique_id > max_uid {
                max_uid = parsed.unique_id;
            }
            let is_eq = (parsed.flag_values & 1) != 0;
            let is_marked = (parsed.flag_values & 4) != 0;
            if is_eq {
                hero_equipped.insert(parsed.for_hero_body.clone());
            }
            // Upgrade any kept Lv.4 equipped/marked ball? Keep original untouched to preserve player items!
            if parsed.ball_level >= MAX_ESR_BALL_LEVEL {
                *hero_lv5_count.entry(parsed.for_hero_body.clone()).or_insert(0) += 1;
            }
            // Keep existing balls that are equipped, marked, or already Lv.5 (avoids cluttering with weak Lv.1-3 drops)
            if is_eq || is_marked || parsed.ball_level >= MAX_ESR_BALL_LEVEL {
                if (parsed.flag_values & 2) == 0 {
                    parsed.flag_values |= 2;
                    let updated = serde_json::to_string(&parsed).unwrap_or_else(|_| e.value.clone());
                    kept_entries.push(crate::nrbf::NrbfEntry {
                        key: e.key.clone(),
                        value: updated,
                    });
                } else {
                    kept_entries.push(e.clone());
                }
            }
        }
    }

    // Also inspect AccountESRSeedInfo.previousEsrBallID so new IDs are strictly monotonic
    let mut seed_dict = session
        .read_nrbf_dict("ExclusiveSixRealmSeed")
        .unwrap_or_else(|_| NrbfDict::new(NrbfDictKind::StringString));
    let mut acct_seed = seed_dict
        .get("AccountESRSeedInfo")
        .and_then(|s| serde_json::from_str::<AccountEsrSeedInfo>(s).ok())
        .unwrap_or(AccountEsrSeedInfo {
            character_random_seed: 946_682_069,
            character_seed_used_count: 70,
            fixed_seed_mask: 2_091_819_851,
            previous_esr_ball_id: max_uid,
        });
    if acct_seed.previous_esr_ball_id > max_uid {
        max_uid = acct_seed.previous_esr_ball_id;
    }

    let mut next_uid = max_uid + 1;
    let mut added = 0usize;

    for profile in HERO_ESR_PROFILES {
        let cur_lv5 = hero_lv5_count.get(profile.body_name).copied().unwrap_or(0);
        if cur_lv5 >= TARGET_ESR_BALLS_PER_HERO {
            continue;
        }
        let need = TARGET_ESR_BALLS_PER_HERO - cur_lv5;
        let already_eq = hero_equipped.contains(profile.body_name);
        let generated = build_4_lv5_esr_balls_for_hero(profile, next_uid, already_eq);
        for (idx, mut ball) in generated.into_iter().take(need).enumerate() {
            ball.unique_id = next_uid;
            if idx == 0 && !already_eq {
                ball.flag_values = 3;
                hero_equipped.insert(profile.body_name.to_string());
            } else {
                ball.flag_values = 2;
            }
            let key = format!("ESRBallSaveData@{}@{}", ball.for_hero_body, ball.unique_id);
            let json = serde_json::to_string(&ball).map_err(|e| OwlError::Json(e.to_string()))?;
            kept_entries.push(crate::nrbf::NrbfEntry { key, value: json });
            next_uid += 1;
            added += 1;
        }
    }

    save_dict.entries = kept_entries;
    save_dict.version = save_dict.version.saturating_add(1);
    let total = save_dict.entries.len();
    session.write_nrbf_dict("ExclusiveSixRealmBallSave", &save_dict)?;

    // Sync AccountESRSeedInfo.previousEsrBallID >= max uniqueID
    acct_seed.previous_esr_ball_id = acct_seed.previous_esr_ball_id.max(next_uid - 1);
    let seed_json = serde_json::to_string(&acct_seed).map_err(|e| OwlError::Json(e.to_string()))?;
    seed_dict.set("AccountESRSeedInfo", seed_json);
    session.write_nrbf_dict("ExclusiveSixRealmSeed", &seed_dict)?;

    // Ensure ESR system unlock + tickets exist
    let _ = session.patch_nrbf_entry(
        "Travel",
        "ESRBall_IU",
        "1",
        Some(NrbfDictKind::StringEncryptValue),
    );
    let _ = session.patch_nrbf_entry(
        "GameData",
        "ESRIdentifyTicketCount",
        "200",
        Some(NrbfDictKind::StringEncryptValue),
    );
    let _ = session.patch_nrbf_entry(
        "SixCycleOrb",
        "ESROrbUpgradeTicketCount",
        "200",
        Some(NrbfDictKind::StringEncryptValue),
    );

    Ok((added, total))
}
