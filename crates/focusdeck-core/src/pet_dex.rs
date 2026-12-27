//! 240-Species Digital Pet Encyclopedia & Branching Evolution Engine (100% Pure Rust).
//!
//! Structure: 10 Distinct Elemental/Craft Families × 8 Evolution Stages = EXACTLY 240 Unique Named Species (#001..#240):
//! - Stage 0 (数码蛋期): 10 species (1 egg per family — hatches at 100 XP!)
//! - Stage 1 (幼年期):   20 species (2 branches/family: Coding/Command vs Guard/Explore)
//! - Stage 2 (成长期):   30 species (3 branches/family: Strike / Guard / Insight)
//! - Stage 3 (成熟期):   40 species (4 branches/family: 4 engineering genes)
//! - Stage 4 (稳定期):   40 species (4 branches/family)
//! - Stage 5 (究极体):   40 species (4 branches/family)
//! - Stage 6 (超极体):   40 species (4 branches/family)
//! - Stage 7 (飞升体):   20 species (2 mythic branches/family: Radiant vs Astral)
//! Total = 10 + 20 + 30 + 40 + 40 + 40 + 40 + 20 = 240 unique collectible species!

use crate::companion::{EngineeringGenes, EvolutionStage};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PetFamily {
    Ember,   // 0: 炽焰系
    Frost,   // 1: 霜澜系
    Verdant, // 2: 森语系
    Astral,  // 3: 星穹系
    Iron,    // 4: 玄铁系
    Volt,    // 5: 雷霆系
    Tide,    // 6: 潮汐系
    Terra,   // 7: 岩核系
    Shade,   // 8: 幽影系
    Dawn,    // 9: 晨曦系
}

impl PetFamily {
    pub const ALL: [PetFamily; 10] = [
        PetFamily::Ember,
        PetFamily::Frost,
        PetFamily::Verdant,
        PetFamily::Astral,
        PetFamily::Iron,
        PetFamily::Volt,
        PetFamily::Tide,
        PetFamily::Terra,
        PetFamily::Shade,
        PetFamily::Dawn,
    ];

    pub fn index(self) -> usize {
        match self {
            PetFamily::Ember => 0,
            PetFamily::Frost => 1,
            PetFamily::Verdant => 2,
            PetFamily::Astral => 3,
            PetFamily::Iron => 4,
            PetFamily::Volt => 5,
            PetFamily::Tide => 6,
            PetFamily::Terra => 7,
            PetFamily::Shade => 8,
            PetFamily::Dawn => 9,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            PetFamily::Ember => "炽焰",
            PetFamily::Frost => "霜澜",
            PetFamily::Verdant => "森语",
            PetFamily::Astral => "星穹",
            PetFamily::Iron => "玄铁",
            PetFamily::Volt => "雷霆",
            PetFamily::Tide => "潮汐",
            PetFamily::Terra => "岩核",
            PetFamily::Shade => "幽影",
            PetFamily::Dawn => "晨曦",
        }
    }

    pub fn egg_title(self) -> &'static str {
        match self {
            PetFamily::Ember => "炽焰龙蛋",
            PetFamily::Frost => "霜澜灵蛋",
            PetFamily::Verdant => "森语芽蛋",
            PetFamily::Astral => "星穹幻蛋",
            PetFamily::Iron => "玄铁核蛋",
            PetFamily::Volt => "雷霆电蛋",
            PetFamily::Tide => "潮汐珠蛋",
            PetFamily::Terra => "岩核晶蛋",
            PetFamily::Shade => "幽影墨蛋",
            PetFamily::Dawn => "晨曦光蛋",
        }
    }

    pub fn personality(self) -> &'static str {
        match self {
            PetFamily::Ember => "干脆利落，偏爱写代码与跑通测试",
            PetFamily::Frost => "冷静克制，擅长审阅边界与守护心流",
            PetFamily::Verdant => "温润沉着，偏爱重构整洁与长期养护",
            PetFamily::Astral => "好奇敏锐，擅长跨期检索与多模态识图",
            PetFamily::Iron => "严谨守纪，紧盯高危红线与分支隔离",
            PetFamily::Volt => "敏捷高效，热爱并发多任务极速推进",
            PetFamily::Tide => "顺滑流畅，擅长异步整理与长会话续航",
            PetFamily::Terra => "厚重可靠，注重基建稳定与零回归交付",
            PetFamily::Shade => "静默专注，夜间陪伴排障与漏洞审计",
            PetFamily::Dawn => "明亮温暖，善于收网总结与正向鼓舞",
        }
    }

    /// Natural, warm-harmonized RGB `(primary, accent)` per family (no harsh AI neon).
    pub fn colors(self) -> ([u8; 3], [u8; 3]) {
        match self {
            PetFamily::Ember => ([214, 112, 68], [244, 192, 114]),
            PetFamily::Frost => ([116, 162, 198], [202, 224, 238]),
            PetFamily::Verdant => ([104, 164, 122], [186, 218, 174]),
            PetFamily::Astral => ([152, 124, 188], [218, 192, 232]),
            PetFamily::Iron => ([136, 146, 152], [198, 206, 208]),
            PetFamily::Volt => ([216, 174, 74], [246, 224, 148]),
            PetFamily::Tide => ([86, 156, 166], [176, 218, 220]),
            PetFamily::Terra => ([174, 132, 92], [224, 194, 156]),
            PetFamily::Shade => ([112, 102, 126], [186, 168, 198]),
            PetFamily::Dawn => ([224, 156, 102], [250, 224, 182]),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyShape {
    EggOvoid,
    ChibiRound,
    Dragonoid,
    Feline,
    Vulpine,
    Avian,
    GolemHex,
    Aquatic,
    Ursine,
    SpiritWisp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeadFeature {
    None,
    TwinHorns,
    CatEars,
    FoxEars,
    Antlers,
    Antenna,
    PlumeCrest,
    FinCrown,
    CrystalSpike,
    ShadowTuft,
    SunHalo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Appendage {
    None,
    FlameTail,
    FluffyTail,
    LeafCape,
    StarOrbs,
    ShieldPlates,
    BoltWings,
    WaveFins,
    CrystalRing,
    ShadowCloak,
    SolarWings,
}

#[derive(Debug, Clone)]
pub struct PetSpecies {
    pub id: u16, // 1..=240
    pub family: PetFamily,
    pub stage: EvolutionStage,
    pub branch: u8, // 0..3
    pub name: String,
    pub title: String,
    pub body: BodyShape,
    pub head: HeadFeature,
    pub appendage: Appendage,
    pub primary_rgb: [u8; 3],
    pub accent_rgb: [u8; 3],
}

// Curated per-family species names across all 8 stages (24 unique species per family × 10 families = 240!)
// Format per family:
//   stage0: 1 | stage1: 2 | stage2: 3 | stage3: 4 | stage4: 4 | stage5: 4 | stage6: 4 | stage7: 2
const SPECIES_TABLE: [[&str; 24]; 10] = [
    // 0. 炽焰系 (Ember) #001..#024
    [
        "炽焰龙蛋",
        "火苗团", "炭豆仔",
        "赤鳞蜥", "灰烬狐", "小熔岩兽",
        "炎爪龙", "红莲骑士", "熔核狮", "赤羽雕",
        "赤炎暴龙", "炽甲战将", "业火麒麟", "流焰凰",
        "烈日炎龙", "熔岩霸主", "红莲神将", "焚天朱雀",
        "超炽炎帝", "星火龙皇", "无双熔尊", "赤穹战神",
        "太初炎龙神", "终焉火凤皇",
    ],
    // 1. 霜澜系 (Frost) #025..#048
    [
        "霜澜灵蛋",
        "雪球仔", "冰晶滴",
        "霜尾狐", "雪羽枭", "寒霜兔",
        "冰棱狼", "霜镜猫", "寒涛豹", "冰晶鹿",
        "极光冰狐", "霜甲骑兵", "寒渊白虎", "雪瀑天鹅",
        "凛冬冰龙", "霜星女王", "永冻巨鲸", "寒月神狼",
        "超霜极尊", "镜雪剑圣", "冰河帝王", "玄霜仙狐",
        "太阴冰凰", "苍穹永冻神",
    ],
    // 2. 森语系 (Verdant) #049..#072
    [
        "森语芽蛋",
        "嫩芽团", "露珠灵",
        "青叶松鼠", "苔藓龟", "花冠鹿",
        "翠藤豹", "棘盾树人", "林风隼", "灵芝狐",
        "古木守卫", "翡翠羚王", "繁花精灵", "森影巨枭",
        "苍翠龙兽", "世界树灵", "碧玉神鹿", "荆棘剑圣",
        "超森大德鲁", "万木之王", "青帝灵兽", "翠穹圣凤",
        "生命古树神", "太古森灵皇",
    ],
    // 3. 星穹系 (Astral) #073..#096
    [
        "星穹幻蛋",
        "星尘团", "微光仔",
        "月纹猫", "星屑兔", "棱镜灵",
        "星轨灵猫", "幻梦独角", "彗星狐", "天秤使者",
        "星环圣猫", "银河贤者", "流星天马", "星云魔导",
        "紫微星龙", "穹顶预言者", "星海织梦灵", "天璇战姬",
        "超星神猫", "银河观测皇", "群星大祭司", "星界裁决者",
        "永恒星穹神", "创世银河皇",
    ],
    // 4. 玄铁系 (Iron) #097..#120
    [
        "玄铁核蛋",
        "螺母仔", "小齿轮",
        "铁壳甲虫", "铜芯犬", "钢翼燕",
        "玄铁傀儡", "重盾机兵", "发条狮", "磁轨猎隼",
        "秘银守望者", "泰坦战甲", "精钢剑士", "核心工匠",
        "玄钢巨神兵", "壁垒圣骑士", "星铁统帅", "天工龙机",
        "超核泰坦", "绝对壁垒皇", "穹铁机械神", "无限齿轮王",
        "原初天工神", "不朽玄铁帝",
    ],
    // 5. 雷霆系 (Volt) #121..#144
    [
        "雷霆电蛋",
        "电火花", "噼啪球",
        "闪尾貂", "雷绒雀", "磁力鼠",
        "迅雷猎豹", "雷角羊", "电磁鹰", "脉冲狼",
        "奔雷战狮", "雷鸣武士", "苍雷翼龙", "电弧天狐",
        "九霄雷龙", "风暴主宰", "紫电剑尊", "雷霆神鹰",
        "超雷帝王", "极速光雷皇", "磁暴星神", "天罚雷尊",
        "太虚雷帝", "苍穹神雷皇",
    ],
    // 6. 潮汐系 (Tide) #145..#168
    [
        "潮汐珠蛋",
        "泡泡仔", "水滴灵",
        "浪花獭", "珊瑚龟", "碧波鱼",
        "激流海狮", "珍珠灵蛇", "潮鸣鲸", "水镜鹤",
        "沧海蛟龙", "深海骑鲸", "碧涛圣龟", "霓虹水母",
        "溟海龙王", "潮汐祭司", "深渊海皇", "水月神鹤",
        "超溟沧龙", "碧海圣主", "千涛龙尊", "渊海先知",
        "四海龙神", "太清沧溟皇",
    ],
    // 7. 岩核系 (Terra) #169..#192
    [
        "岩核晶蛋",
        "鹅卵仔", "小晶块",
        "沙丘鼠", "砾石熊", "琥珀甲",
        "岩铠巨熊", "琥珀蝎", "玄武石龟", "晶石山羊",
        "山岳巨像", "砂金狮王", "晶簇守卫", "大地犀王",
        "镇岳岩龙", "琥珀神兽", "厚土泰坦", "裂谷霸主",
        "超岩巨神", "山河镇守皇", "晶核大地王", "昆仑圣像",
        "太岳地神", "万山之祖皇",
    ],
    // 8. 幽影系 (Shade) #193..#216
    [
        "幽影墨蛋",
        "墨点团", "微影灵",
        "夜羽鸦", "幻耳蝠", "暗纹猫",
        "影爪黑豹", "月夜灵枭", "雾影狐", "幽灯使",
        "暗月剑客", "幻夜影龙", "深影大鸦", "幽兰魅狐",
        "永夜君主", "暗星游侠", "影界守夜人", "黑曜魔龙",
        "超影夜皇", "幽冥先知", "暗幕大领主", "寂夜剑神",
        "太幽影神", "无垠夜穹皇",
    ],
    // 9. 晨曦系 (Dawn) #217..#240
    [
        "晨曦光蛋",
        "朝露团", "暖阳仔",
        "金羽雀", "白绒羊", "光翼蝶",
        "辉光灵鹿", "晨星狮", "圣羽鹰", "暖玉狐",
        "圣光骑士", "拂晓天鹅", "金阳战狮", "曙光贤者",
        "日冕金凤", "圣辉天龙", "晨曦大天使", "金轮神鹿",
        "超阳圣皇", "曙光裁决者", "天辉金凤", "永恒暖阳尊",
        "太曦日神", "创世光凤皇",
    ],
];

const STAGE_SLOT_OFFSET: [usize; 8] = [0, 1, 3, 6, 10, 14, 18, 22];
const STAGE_BRANCH_COUNT: [usize; 8] = [1, 2, 3, 4, 4, 4, 4, 2];

pub const TOTAL_SPECIES_COUNT: usize = 240;

fn shift_rgb(base: [u8; 3], stage: EvolutionStage, branch: u8) -> [u8; 3] {
    let s = stage.index() as i16;
    let (dr, dg, db): (i16, i16, i16) = match branch % 4 {
        0 => (s * 4, s * 2 - 4, -s * 2),
        1 => (-16 + s * 2, 12 + s * 3, 22 + s * 2),
        2 => (18 + s * 2, -16 + s * 2, 18 + s * 3),
        _ => (22 + s * 3, 18 + s * 2, -14 + s),
    };
    [
        (base[0] as i16 + dr).clamp(40, 246) as u8,
        (base[1] as i16 + dg).clamp(40, 246) as u8,
        (base[2] as i16 + db).clamp(40, 246) as u8,
    ]
}

fn visual_dna(family: PetFamily, stage: EvolutionStage, branch: u8) -> (BodyShape, HeadFeature, Appendage) {
    if stage == EvolutionStage::Egg {
        return (BodyShape::EggOvoid, HeadFeature::None, Appendage::None);
    }
    let fi = family.index();
    let si = stage.index();

    if stage == EvolutionStage::Hatchling {
        let body = if branch == 0 {
            match family {
                PetFamily::Ember | PetFamily::Astral | PetFamily::Volt | PetFamily::Shade => BodyShape::SpiritWisp,
                PetFamily::Tide => BodyShape::Aquatic,
                PetFamily::Iron => BodyShape::GolemHex,
                _ => BodyShape::ChibiRound,
            }
        } else {
            match family {
                PetFamily::Verdant | PetFamily::Terra => BodyShape::Ursine,
                PetFamily::Dawn | PetFamily::Frost => BodyShape::Avian,
                _ => BodyShape::ChibiRound,
            }
        };
        let head = match (family, branch) {
            (PetFamily::Ember, 0) => HeadFeature::PlumeCrest,
            (PetFamily::Ember, _) => HeadFeature::TwinHorns,
            (PetFamily::Frost, 0) => HeadFeature::FoxEars,
            (PetFamily::Frost, _) => HeadFeature::CrystalSpike,
            (PetFamily::Verdant, 0) => HeadFeature::Antlers,
            (PetFamily::Verdant, _) => HeadFeature::PlumeCrest,
            (PetFamily::Astral, 0) => HeadFeature::CatEars,
            (PetFamily::Astral, _) => HeadFeature::SunHalo,
            (PetFamily::Iron, 0) => HeadFeature::Antenna,
            (PetFamily::Iron, _) => HeadFeature::CrystalSpike,
            (PetFamily::Volt, 0) => HeadFeature::FoxEars,
            (PetFamily::Volt, _) => HeadFeature::Antenna,
            (PetFamily::Tide, 0) => HeadFeature::FinCrown,
            (PetFamily::Tide, _) => HeadFeature::PlumeCrest,
            (PetFamily::Terra, 0) => HeadFeature::CrystalSpike,
            (PetFamily::Terra, _) => HeadFeature::TwinHorns,
            (PetFamily::Shade, 0) => HeadFeature::ShadowTuft,
            (PetFamily::Shade, _) => HeadFeature::CatEars,
            (PetFamily::Dawn, 0) => HeadFeature::SunHalo,
            (PetFamily::Dawn, _) => HeadFeature::PlumeCrest,
        };
        let app = if branch == 0 { Appendage::None } else { Appendage::FluffyTail };
        return (body, head, app);
    }

    const BODIES: [BodyShape; 9] = [
        BodyShape::Dragonoid,
        BodyShape::Vulpine,
        BodyShape::Ursine,
        BodyShape::GolemHex,
        BodyShape::Feline,
        BodyShape::Avian,
        BodyShape::Aquatic,
        BodyShape::SpiritWisp,
        BodyShape::ChibiRound,
    ];
    const HEADS: [HeadFeature; 10] = [
        HeadFeature::TwinHorns,
        HeadFeature::FoxEars,
        HeadFeature::CrystalSpike,
        HeadFeature::PlumeCrest,
        HeadFeature::CatEars,
        HeadFeature::Antlers,
        HeadFeature::Antenna,
        HeadFeature::FinCrown,
        HeadFeature::ShadowTuft,
        HeadFeature::SunHalo,
    ];
    const APPENDAGES: [Appendage; 10] = [
        Appendage::FlameTail,
        Appendage::FluffyTail,
        Appendage::ShieldPlates,
        Appendage::SolarWings,
        Appendage::BoltWings,
        Appendage::LeafCape,
        Appendage::StarOrbs,
        Appendage::WaveFins,
        Appendage::CrystalRing,
        Appendage::ShadowCloak,
    ];

    let body = match (family, si, branch) {
        (PetFamily::Ember, 2, 0) => BodyShape::Dragonoid, // 赤鳞蜥
        (PetFamily::Ember, 2, 1) => BodyShape::Vulpine,   // 灰烬狐
        (PetFamily::Ember, 2, 2) => BodyShape::Ursine,    // 小熔岩兽
        (PetFamily::Ember, 3, 0) => BodyShape::Dragonoid, // 炎爪龙
        (PetFamily::Ember, 3, 1) => BodyShape::GolemHex,  // 红莲骑士
        (PetFamily::Ember, 3, 2) => BodyShape::Feline,    // 熔核狮
        (PetFamily::Ember, 3, 3) => BodyShape::Avian,     // 赤羽雕
        (PetFamily::Ember, 4, 0) => BodyShape::Dragonoid, // 赤炎暴龙
        (PetFamily::Ember, 4, 1) => BodyShape::GolemHex,  // 炽甲战将
        (PetFamily::Ember, 4, 2) => BodyShape::Vulpine,   // 业火麒麟
        (PetFamily::Ember, 4, 3) => BodyShape::Avian,     // 流焰凰
        _ => BODIES[(fi + (branch as usize) * 3 + si) % BODIES.len()],
    };

    let head = match (family, si, branch) {
        (PetFamily::Ember, 2, 0) => HeadFeature::TwinHorns,
        (PetFamily::Ember, 2, 1) => HeadFeature::FoxEars,
        (PetFamily::Ember, 2, 2) => HeadFeature::CrystalSpike,
        (PetFamily::Ember, 3, 0) => HeadFeature::TwinHorns,
        (PetFamily::Ember, 3, 1) => HeadFeature::PlumeCrest,
        (PetFamily::Ember, 3, 2) => HeadFeature::SunHalo,
        (PetFamily::Ember, 3, 3) => HeadFeature::PlumeCrest,
        (PetFamily::Ember, 4, 0) => HeadFeature::TwinHorns,
        (PetFamily::Ember, 4, 1) => HeadFeature::Antenna,
        (PetFamily::Ember, 4, 2) => HeadFeature::Antlers,
        (PetFamily::Ember, 4, 3) => HeadFeature::SunHalo,
        _ => HEADS[(fi + (branch as usize) * 2 + si * 3) % HEADS.len()],
    };

    let appendage = match (family, si, branch) {
        (PetFamily::Ember, 2, 0) => Appendage::FlameTail,
        (PetFamily::Ember, 2, 1) => Appendage::FluffyTail,
        (PetFamily::Ember, 2, 2) => Appendage::ShieldPlates,
        (PetFamily::Ember, 3, 0) => Appendage::FlameTail,
        (PetFamily::Ember, 3, 1) => Appendage::ShieldPlates,
        (PetFamily::Ember, 3, 2) => Appendage::CrystalRing,
        (PetFamily::Ember, 3, 3) => Appendage::SolarWings,
        (PetFamily::Ember, 4, 0) => Appendage::BoltWings,
        (PetFamily::Ember, 4, 1) => Appendage::ShieldPlates,
        (PetFamily::Ember, 4, 2) => Appendage::StarOrbs,
        (PetFamily::Ember, 4, 3) => Appendage::SolarWings,
        _ => APPENDAGES[(fi + (branch as usize) * 3 + si) % APPENDAGES.len()],
    };

    (body, head, appendage)
}

fn branch_title(stage: EvolutionStage, branch: u8) -> &'static str {
    match stage {
        EvolutionStage::Egg => "未孵化数码蛋",
        EvolutionStage::Hatchling => if branch == 0 { "初生执行系" } else { "初生灵感系" },
        EvolutionStage::Rookie => match branch {
            0 => "锋芒路线",
            1 => "守御路线",
            _ => "灵动路线",
        },
        EvolutionStage::Ascended => if branch == 0 { "太初圣辉" } else { "星穹神话" },
        _ => match branch {
            0 => "匠心编码支",
            1 => "铁壁守卫支",
            2 => "群星统御支",
            _ => "全视探索支",
        },
    }
}

/// Builds the complete 240-species encyclopedia deterministically (0 external files, <20 KB).
pub fn all_pet_species() -> Vec<PetSpecies> {
    let mut out = Vec::with_capacity(TOTAL_SPECIES_COUNT);
    let mut id: u16 = 1;
    for fam in PetFamily::ALL {
        let fi = fam.index();
        let (base_p, base_a) = fam.colors();
        for stage in EvolutionStage::all() {
            let si = stage.index();
            let offset = STAGE_SLOT_OFFSET[si];
            let count = STAGE_BRANCH_COUNT[si];
            for b in 0..count {
                let name = SPECIES_TABLE[fi][offset + b];
                let (body, head, appendage) = visual_dna(fam, stage, b as u8);
                out.push(PetSpecies {
                    id,
                    family: fam,
                    stage,
                    branch: b as u8,
                    name: name.to_string(),
                    title: format!("{}系 · {}", fam.label(), branch_title(stage, b as u8)),
                    body,
                    head,
                    appendage,
                    primary_rgb: shift_rgb(base_p, stage, b as u8),
                    accent_rgb: shift_rgb(base_a, stage, b as u8),
                });
                id += 1;
            }
        }
    }
    out
}

pub fn get_species_by_id(id: u16) -> PetSpecies {
    let all = all_pet_species();
    let idx = (id.saturating_sub(1) as usize).min(all.len() - 1);
    all[idx].clone()
}

/// Deterministically resolves which of the 240 species a pet evolves into based on its Family, Stage & 4 Engineering Genes!
pub fn resolve_species(family: PetFamily, stage: EvolutionStage, genes: &EngineeringGenes) -> PetSpecies {
    let si = stage.index();
    let branch_cnt = STAGE_BRANCH_COUNT[si];
    let branch = match branch_cnt {
        1 => 0usize,
        2 => {
            if genes.coding + genes.command >= genes.guard + genes.explore {
                0
            } else {
                1
            }
        }
        3 => {
            let a = genes.coding;
            let b = genes.guard + genes.command;
            let c = genes.explore;
            if a >= b && a >= c { 0 } else if b >= c { 1 } else { 2 }
        }
        _ => {
            let vals = [genes.coding, genes.guard, genes.command, genes.explore];
            vals.iter()
                .enumerate()
                .max_by_key(|&(_, &v)| v)
                .map(|(i, _)| i)
                .unwrap_or(0)
        }
    };
    let slot = STAGE_SLOT_OFFSET[si] + branch.min(branch_cnt - 1);
    let species_id = (family.index() * 24 + slot + 1) as u16;
    get_species_by_id(species_id)
}
