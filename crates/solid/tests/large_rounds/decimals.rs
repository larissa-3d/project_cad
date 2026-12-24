use super::arithmetic::{
    cut_dome_cap_area, cut_dome_volume, dimpled_dome_top_area, dimpled_dome_volume, dome_cap_area,
    dome_volume, plate_edge_area, plate_volume, ring_of_one_circle_volume, ring_top_area,
    ring_volume, slab_top_area, slab_volume,
};
use super::bodies::{Arc, RING_FROM, RING_TO};

/// One of the figures the bodies are held to, and what it is at each of `RADII`
/// worked out in decimals of eighty digits, in closed forms where there is one
/// and by Gauss' rule for the slab.
pub struct Decimals {
    pub what: &'static str,
    pub arithmetic: fn(f64) -> f64,
    pub figures: [f64; 4],
}

pub fn decimals() -> [Decimals; 16] {
    [
        Decimals {
            what: "the volume of a dome",
            arithmetic: dome_volume,
            figures: [
                188.41871929914106,
                185.62926823222432,
                185.35039488976224,
                185.3225076272519,
            ],
        },
        Decimals {
            what: "the volume of a dome cut by a half ring",
            arithmetic: cut_dome_volume,
            figures: [
                157.7164701047066,
                155.57121086926907,
                155.35673748204258,
                155.33529019583605,
            ],
        },
        Decimals {
            what: "the volume of a slab of a dome",
            arithmetic: slab_volume,
            figures: [
                65.19708824135829,
                64.26301543728505,
                64.16963302459511,
                64.16029480818388,
            ],
        },
        Decimals {
            what: "the volume of a dimpled dome",
            arithmetic: dimpled_dome_volume,
            figures: [
                706.3489788395619,
                706.0157282333868,
                705.9824038259134,
                705.9790713858192,
            ],
        },
        Decimals {
            what: "the volume of a crowned ring",
            arithmetic: |tube| ring_volume(Arc::Crowned, tube),
            figures: [
                1574.8871339929087,
                1571.2053885300807,
                1570.837232949432,
                1570.8004174103312,
            ],
        },
        Decimals {
            what: "the volume of a hollowed ring",
            arithmetic: |tube| ring_volume(Arc::Hollowed, tube),
            figures: [
                1566.7055195968844,
                1570.3872650597127,
                1570.7554206403613,
                1570.7922361794622,
            ],
        },
        Decimals {
            what: "the volume of a ring of one circle",
            arithmetic: |tube| ring_of_one_circle_volume([RING_FROM, RING_TO], tube),
            figures: [
                157075.54196817614,
                1570795.9177332574,
                15707963.227042811,
                157079632.67539904,
            ],
        },
        Decimals {
            what: "the volume of a crowned plate",
            arithmetic: |tube| plate_volume(Arc::Crowned, tube),
            figures: [
                5029.900048688582,
                5026.883355762651,
                5026.581756132428,
                5026.551596776503,
            ],
        },
        Decimals {
            what: "the volume of a hollowed plate",
            arithmetic: |tube| plate_volume(Arc::Hollowed, tube),
            figures: [
                5023.197783288222,
                5026.213149128824,
                5026.514735488951,
                5026.544894712176,
            ],
        },
        Decimals {
            what: "the cap of a dome",
            arithmetic: dome_cap_area,
            figures: [
                88.26283600489306,
                88.24749256911343,
                88.24733918862967,
                88.24733765483022,
            ],
        },
        Decimals {
            what: "the cap of a dome cut by a half ring",
            arithmetic: cut_dome_cap_area,
            figures: [
                58.269380248715386,
                58.260921177876135,
                58.26083661499047,
                58.26083576936439,
            ],
        },
        Decimals {
            what: "the top of a slab of a dome",
            arithmetic: slab_top_area,
            figures: [
                30.557568815215863,
                30.552082648734203,
                30.552027805687473,
                30.552027257258864,
            ],
        },
        Decimals {
            what: "the top of a dimpled dome",
            arithmetic: dimpled_dome_top_area,
            figures: [
                88.24906041898299,
                88.2473548659648,
                88.24733781160344,
                88.24733764105996,
            ],
        },
        Decimals {
            what: "the top of a ring",
            arithmetic: ring_top_area,
            figures: [
                392.70930895643045,
                392.69918396418194,
                392.69908272137803,
                392.6990817089507,
            ],
        },
        Decimals {
            what: "the crowned edge of a plate",
            arithmetic: |tube| plate_edge_area(Arc::Crowned, tube),
            figures: [
                502.83076084242884,
                502.67166351772994,
                502.6565009282136,
                502.6549921343527,
            ],
        },
        Decimals {
            what: "the hollowed edge of a plate",
            arithmetic: |tube| plate_edge_area(Arc::Hollowed, tube),
            figures: [
                502.4956442211513,
                502.6381531826875,
                502.6531498960363,
                502.6546570311363,
            ],
        },
    ]
}
