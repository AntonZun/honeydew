//! The Toxic Biohazard panel (type 53): 6 tabs matching the hardware layout.

use crate::panels::build::*;

pub fn panel() -> Option<Panel> {
    Some(Panel::new(vstack([
        tabs(0, "MAIN · OSC 1-3 · OSC 4-6 · FM MTX · FILTER · LFO/FX").h(Size::U(1.25)),
        vstack([
            hstack([
                spinner(10100, "Preset").p(1).w(Size::Flex(2.5)),
                toggle_right(10900, "Mono").p(8).w(Size::Flex(1.0)),
            ]),
            hstack([
                knob(10200, "Volume").p(2),
                knob(10300, "Pan").p(3),
                knob(10400, "Drive").p(10),
                knob(10500, "Unison").p(4),
                knob(10600, "Detune").p(5),
                knob(10700, "Spread").p(6),
                knob(10800, "Glide").p(7),
            ]),
        ])
        .show(Show::Tab(0)),
        vstack([
            hstack([
                knob(21100, "Op1 Wave").p(35),
                knob(21200, "Op1 Ratio").p(36),
                knob(21300, "Op1 Fine").p(37),
                knob(21400, "Op1 Level").p(38),
                v_slider(21500, "Op1 Atk").p(39),
                v_slider(21600, "Op1 Dec").p(40),
                v_slider(21700, "Op1 Rel").p(41),
            ]),
            hstack([
                knob(22100, "Op2 Wave").p(42),
                knob(22200, "Op2 Ratio").p(43),
                knob(22300, "Op2 Fine").p(44),
                knob(22400, "Op2 Level").p(45),
                v_slider(22500, "Op2 Atk").p(46),
                v_slider(22600, "Op2 Dec").p(47),
                v_slider(22700, "Op2 Rel").p(48),
            ]),
            hstack([
                knob(23100, "Op3 Wave").p(49),
                knob(23200, "Op3 Ratio").p(50),
                knob(23300, "Op3 Fine").p(51),
                knob(23400, "Op3 Level").p(52),
                v_slider(23500, "Op3 Atk").p(53),
                v_slider(23600, "Op3 Dec").p(54),
                v_slider(23700, "Op3 Rel").p(55),
            ]),
        ])
        .show(Show::Tab(1)),
        vstack([
            hstack([
                knob(31100, "Op4 Wave").p(56),
                knob(31200, "Op4 Ratio").p(57),
                knob(31300, "Op4 Fine").p(58),
                knob(31400, "Op4 Level").p(59),
                v_slider(31500, "Op4 Atk").p(60),
                v_slider(31600, "Op4 Dec").p(61),
                v_slider(31700, "Op4 Rel").p(62),
            ]),
            hstack([
                knob(32100, "Op5 Wave").p(63),
                knob(32200, "Op5 Ratio").p(64),
                knob(32300, "Op5 Fine").p(65),
                knob(32400, "Op5 Level").p(66),
                v_slider(32500, "Op5 Atk").p(67),
                v_slider(32600, "Op5 Dec").p(68),
                v_slider(32700, "Op5 Rel").p(69),
            ]),
            hstack([
                knob(33100, "Op6 Wave").p(70),
                knob(33200, "Op6 Ratio").p(71),
                knob(33300, "Op6 Fine").p(72),
                knob(33400, "Op6 Level").p(73),
                v_slider(33500, "Op6 Atk").p(74),
                v_slider(33600, "Op6 Dec").p(75),
                v_slider(33700, "Op6 Rel").p(76),
            ]),
        ])
        .show(Show::Tab(2)),
        vstack([
            hstack([
                knob(41100, "2 -> 1").p(77),
                knob(41200, "3 -> 1").p(80),
                knob(41300, "4 -> 1").p(82),
                knob(41400, "5 -> 1").p(84),
                knob(41500, "6 -> 1").p(86),
                knob(41600, "1 -> 1 FB").p(87),
            ]),
            hstack([
                knob(42100, "3 -> 2").p(79),
                knob(42200, "2 -> 2 FB").p(78),
                knob(42300, "4 -> 3").p(81),
                knob(42400, "5 -> 4").p(83),
                knob(42500, "6 -> 5").p(85),
                knob(42600, "6 -> 6 FB").p(88),
            ]),
        ])
        .show(Show::Tab(3)),
        vstack([
            hstack([
                knob(51000, "Filter Mode").p(11),
                knob(52000, "Cutoff").p(12),
                knob(53000, "Resonance").p(13),
                knob(54000, "Env Amt").p(14),
                knob(55000, "Kbd Trk").p(15),
            ]),
            hstack([
                v_slider(56000, "Attack").p(17),
                v_slider(57000, "Decay").p(18),
                v_slider(58000, "Sustain").p(19),
                v_slider(59000, "Release").p(20),
            ]),
        ])
        .show(Show::Tab(4)),
        vstack([
            hstack([
                knob(61000, "LFO1 Rate").p(22),
                knob(62000, "LFO1 Amt").p(23),
                knob(63000, "LFO1 Dest").p(24),
                knob(64000, "LFO2 Rate").p(26),
                knob(65000, "LFO2 Amt").p(27),
            ]),
            hstack([
                knob(66000, "Chorus Mix").p(29),
                knob(67000, "Delay Time").p(31),
                knob(68000, "Delay Fdbk").p(32),
                knob(69000, "Delay Mix").p(34),
            ]),
        ])
        .show(Show::Tab(5)),
    ])))
}
