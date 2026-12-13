use std::path::Path;

use owledit_core::backup::{
    create_backup_from_staging, inspect_backup, verify_and_extract_to_staging, verify_and_read_entry,
};
use owledit_core::crypto::{decode_encrypt_int, encode_encrypt_int, md5_key, OwlCodec};
use owledit_core::nrbf::{NrbfDict, NrbfDictKind};
use owledit_core::sanitizer::sanitize_playerprefs_xml;
use owledit_core::session::OwlSession;
use owledit_core::ssaid::{
    detect_ssaid_format, generate_random_ssaid, inspect_ssaid, update_ssaid_verified, SsaidFormat,
};

#[test]
fn test_crypto_roundtrip_and_known_vectors() {
    let codec = OwlCodec::default();
    assert_eq!(md5_key("GameData"), "a3ebea62920576afe6c9fee22a11bff4");
    assert_eq!(md5_key("SoulStoneCount"), "ad56a815b981310f5355f9cd0299c5b8");

    for sample in ["0", "1", "1000000361", "GoldBread", "", "1234567890123456", "{\"a\":true}"] {
        let enc = codec.encrypt_unity_value(sample).unwrap();
        let dec = codec.decrypt_unity_value(&enc).unwrap();
        assert_eq!(dec, sample);
    }

    let (m, k) = encode_encrypt_int(999_999);
    assert!((200..500).contains(&k));
    assert_eq!(decode_encrypt_int(m, k), 999_999);
}

#[test]
fn test_nrbf_all_kinds_roundtrip() {
    let cases = vec![
        (
            NrbfDictKind::StringEncryptValue,
            vec![("hero_akaisha_hunter", "1"), ("hero_linxiao_singer", "1")],
        ),
        (
            NrbfDictKind::IntEncryptValue,
            vec![("0", "5000"), ("1", "3000"), ("5", "2500")],
        ),
        (
            NrbfDictKind::EnumEncryptValue {
                key_enum: "MenuSkinType".into(),
            },
            vec![("0", "1"), ("13", "1"), ("17", "1")],
        ),
        (
            NrbfDictKind::StringString,
            vec![("asura", "npc_asura_spring2023"), ("ken", "npc_ken_spring2023")],
        ),
        (
            NrbfDictKind::EnumString {
                key_enum: "BodyName".into(),
            },
            vec![("1", "hero_quanhuying"), ("374", "hero_licco")],
        ),
        (
            NrbfDictKind::EnumEnum {
                key_enum: "BodyName".into(),
                val_enum: "Archive+PlayerArchive+TalentName".into(),
            },
            vec![("1", "2"), ("2", "3")],
        ),
    ];

    for (kind, pairs) in cases {
        let mut d = NrbfDict::new(kind.clone());
        for (k, v) in &pairs {
            d.set(*k, *v);
        }
        let b64 = d.to_b64().unwrap();
        assert!(NrbfDict::is_nrbf_b64(&b64));
        let parsed = NrbfDict::parse_b64(&b64).unwrap();
        assert_eq!(parsed.kind, kind);
        assert_eq!(parsed.entries.len(), pairs.len());
        for (k, v) in &pairs {
            assert_eq!(parsed.get(k), Some(*v));
        }
    }
}

#[test]
fn test_ssaid_plain_xml_roundtrip() {
    let xml = br#"<?xml version='1.0' encoding='UTF-8' standalone='yes' ?>
<settings version="-1">
  <setting id="1" name="10234" value="1122334455667788" package="com.chillyroom.zhmr.gp" defaultValue="1122334455667788" defaultSysSet="false" tag="null" />
  <setting id="2" name="10235" value="aabbccddeeff0011" package="com.example.other" defaultValue="aabbccddeeff0011" defaultSysSet="false" tag="null" />
</settings>"#;

    assert_eq!(detect_ssaid_format(xml), SsaidFormat::PlainXml);
    let insp = inspect_ssaid(xml, Some("com.chillyroom.zhmr.gp")).unwrap();
    assert_eq!(insp.entries.len(), 1);
    assert_eq!(insp.entries[0].value, "1122334455667788");

    let new_id = generate_random_ssaid();
    let upd = update_ssaid_verified(xml, "com.chillyroom.zhmr.gp", &new_id).unwrap();
    assert_eq!(upd.old_value, "1122334455667788");
    assert_eq!(upd.new_value, new_id);

    let after = inspect_ssaid(&upd.updated_bytes, None).unwrap();
    assert_eq!(after.entries.len(), 2);
    assert_eq!(after.entries[1].value, "aabbccddeeff0011");
}

#[test]
fn test_backup_owldb_and_sanitizer() {
    let tmp = std::env::temp_dir().join("owledit_core_test_backup");
    let _ = std::fs::remove_dir_all(&tmp);
    let stage = tmp.join("stage");
    let extract = tmp.join("extract");
    let archive = tmp.join("test.owldb");
    std::fs::create_dir_all(stage.join("shared_prefs")).unwrap();

    let xml = br#"<?xml version='1.0' encoding='utf-8' standalone='yes' ?>
<map>
    <string name="LastLoginUid">66589082</string>
    <string name="emptyLocalCloudSaveId">GP_66589082</string>
    <string name="ad56a815b981310f5355f9cd0299c5b8">Qqgy6g%2B9T5hB9k04bbX5Fw%3D%3D</string>
</map>"#;
    std::fs::write(
        stage.join("shared_prefs/com.chillyroom.zhmr.gp.v2.playerprefs.xml"),
        xml,
    )
    .unwrap();

    let manifest = create_backup_from_staging(
        &stage,
        &archive,
        "com.chillyroom.zhmr.gp",
        "chillyroom.otherworld_legends",
        Some("66589082".into()),
        "Unit test backup",
        "TestDevice",
        1700000000000,
    )
    .unwrap();
    assert_eq!(manifest.entries.len(), 1);

    let insp = inspect_backup(&archive).unwrap();
    assert!(insp.integrity_ok);

    let extracted = verify_and_extract_to_staging(&archive, &extract, None).unwrap();
    assert_eq!(extracted.len(), 1);

    let read_back = verify_and_read_entry(
        &archive,
        "shared_prefs/com.chillyroom.zhmr.gp.v2.playerprefs.xml",
    )
    .unwrap();
    assert_eq!(read_back, xml);

    let san = sanitize_playerprefs_xml(&read_back, &[], true).unwrap();
    assert_eq!(san.removed_keys.len(), 2);
    assert_eq!(san.remaining_entries, 1);

    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn test_v390_orbs_esr_and_hidden_npc_skins() {
    let minimal_xml = br#"<?xml version='1.0' encoding='utf-8' standalone='yes' ?>
<map>
    <string name="isFirstLaunch">False</string>
</map>"#;
    let mut session = OwlSession::open_xml_bytes(minimal_xml, OwlCodec::default(), None).unwrap();

    // 1. 320 Six Realms Orbs
    session.apply_preset("fill_320_six_cycle_orbs", None, None).unwrap();
    let orb_dict = session.read_nrbf_dict("SixCycleOrbData").unwrap();
    assert_eq!(orb_dict.entries.len(), 320);
    let mut guids = std::collections::HashSet::new();
    let mut orb_types = std::collections::HashSet::new();
    for e in &orb_dict.entries {
        assert!(guids.insert(e.key.clone()), "Duplicate orb GUID {}", e.key);
        let orb: owledit_core::orbs_esr::SixCycleOrbJson = serde_json::from_str(&e.value).unwrap();
        assert_eq!(orb.guid, e.key);
        assert_eq!(orb.minor_affix_datas.len(), 4);
        orb_types.insert(orb.six_cycle_orb_type);
    }
    assert_eq!(orb_types.len(), 7, "All 7 orb types must be represented");

    // 2. 184+ Lv.5 Rainbow Realmsouls (46 heroes x 4 balls)
    session.apply_preset("fill_184_esr_balls", None, None).unwrap();
    let esr_dict = session.read_nrbf_dict("ExclusiveSixRealmBallSave").unwrap();
    assert_eq!(esr_dict.entries.len(), 46 * 4);
    let mut per_hero: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    let mut max_uid = 0;
    for e in &esr_dict.entries {
        let ball: owledit_core::orbs_esr::EsrBallJson = serde_json::from_str(&e.value).unwrap();
        assert_eq!(ball.ball_level, 5);
        assert_eq!(ball.affix_data.len(), 5);
        assert_eq!(e.key, format!("ESRBallSaveData@{}@{}", ball.for_hero_body, ball.unique_id));
        max_uid = max_uid.max(ball.unique_id);
        *per_hero.entry(ball.for_hero_body).or_insert(0) += 1;
    }
    assert_eq!(per_hero.len(), 46);
    for (h, cnt) in &per_hero {
        assert_eq!(*cnt, 4, "Hero {h} should have 4 Lv.5 realmsouls");
    }
    // Verify AccountESRSeedInfo.previousEsrBallID synced
    let seed_dict = session.read_nrbf_dict("ExclusiveSixRealmSeed").unwrap();
    let seed_val: serde_json::Value =
        serde_json::from_str(seed_dict.get("AccountESRSeedInfo").unwrap()).unwrap();
    assert!(seed_val["previousEsrBallID"].as_i64().unwrap() >= max_uid as i64);

    // 3. Hidden NPC skins 1-tap & direct equip
    session.apply_preset("unlock_hidden_npc_skins", None, None).unwrap();
    let npc_equip = session.read_nrbf_dict("EXNpcSkinEquip").unwrap();
    assert_eq!(npc_equip.get("ken"), Some("npc_ken_hykb"));
    session.set_npc_skin_equip("ken", "npc_ken_4399").unwrap();
    let npc_equip2 = session.read_nrbf_dict("EXNpcSkinEquip").unwrap();
    assert_eq!(npc_equip2.get("ken"), Some("npc_ken_4399"));

    // 4. Full Safe Bundle v3.9.0 & verified XML commit round-trip
    session.apply_preset("full_safe_bundle", None, None).unwrap();
    let commit = session.commit_xml_verified().unwrap();
    let reopened = OwlSession::open_xml_bytes(&commit.xml_bytes, OwlCodec::default(), None).unwrap();
    let dash = reopened.build_dashboard().unwrap();
    assert_eq!(dash.unlock_overview.hero_skins_unlocked, 120);
    assert_eq!(dash.unlock_overview.hero_skin_powers_unlocked, 24);
    assert_eq!(dash.unlock_overview.pets_unlocked, 35);
    assert_eq!(dash.unlock_overview.achievements_completed, 238);
    assert_eq!(dash.unlock_overview.six_cycle_orbs_count, 320);
    assert!(dash.unlock_overview.esr_balls_count >= 184);
    assert_eq!(dash.unlock_overview.hidden_npc_skins_unlocked, 3);
}

#[test]
fn test_real_workspace_save_if_present() {
    let real_save = Path::new(
        "../../com.chillyroom.zhmr.gp/shared_prefs/com.chillyroom.zhmr.gp.v2.playerprefs.xml",
    );
    if !real_save.exists() {
        return;
    }
    let bytes = std::fs::read(real_save).unwrap();
    let mut session = OwlSession::open_xml_bytes(&bytes, OwlCodec::default(), None).unwrap();
    let dash = session.build_dashboard().unwrap();

    assert_eq!(dash.total_entries, 3659);
    assert_eq!(dash.encrypted_entries, 3576);
    assert_eq!(dash.account.uid.as_deref(), Some("66589082"));

    // Verify exact decoded currency values from sample save
    let (red, _, _) = session.get_encrypt_int_pair("RedStoneCount");
    assert_eq!(red, 999_999_999);

    // Apply full safe preset v3.9.0 and commit with self-verification
    session.apply_preset("full_safe_bundle", None, None).unwrap();
    let commit = session.commit_xml_verified().unwrap();
    assert!(commit.modified_entries > 0);
    assert_eq!(commit.total_entries, session.doc.len());

    let reopened = OwlSession::open_xml_bytes(&commit.xml_bytes, OwlCodec::default(), None).unwrap();
    let dash2 = reopened.build_dashboard().unwrap();
    assert_eq!(dash2.unlock_overview.six_cycle_orbs_count, 320);
    assert!(dash2.unlock_overview.esr_balls_count >= 184);
    assert_eq!(dash2.unlock_overview.hero_skins_unlocked, 120);
    assert_eq!(dash2.unlock_overview.pets_unlocked, 35);
    assert_eq!(dash2.unlock_overview.hidden_npc_skins_unlocked, 3);
}
