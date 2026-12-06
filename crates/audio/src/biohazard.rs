//! Toxic Biohazard clone (type 53): 6-operator FM + subtractive synth with 6x6 FM matrix,
//! 6 ADSR envelopes, multimode filter, 2 LFOs, unison, distortion, chorus and stereo delay.

use std::f64::consts::TAU;

use crate::ProcessContext;
use crate::instrument::Instrument;

pub const PARAM_COUNT: usize = 104;

pub const PRESET_NAMES: &[&str] = &[
    "Init Toxic FM",
    "BAS Warm Analog",
    "BAS Xenos FM 1",
    "BAS Xenos FM 2",
    "BAS BigFoot FG",
    "BAS Circuit Bender FG",
    "BAS BioHazard ToTc",
    "BAS Gum Rubber FG",
    "BAS Acid 303 FM",
    "BAS Sub Deep Core",
    "LD Almost Lead",
    "LD Amber Lead" ,
    "LD ETN Lead",
    "LD Virus Saw FM",
    "LD Screamer Sync",
    "LD Cyber Pluck",
    "PAD Angel Voice",
    "PAD Glass Choir",
    "PAD Dark Nebula",
    "ATM Reactor Core",
    "ATM Scorched Skies",
    "ATM Wind Tunnel",
    "ATM Catacombs FG",
    "ATM Nightmares FG",
    "ATM Universe ToTc",
    "KEY 12 bit Sine ToTc",
    "KEY Electric DX Tines",
    "KEY Saxophone BRS",
    "SEQ Toxic Arp 1",
    "PRC FM Metallic Bell",
    "SFX Bio Mutation",
];

pub const DEFAULTS: [f32; PARAM_COUNT] = make_defaults();

const fn make_defaults() -> [f32; PARAM_COUNT] {
    let mut p = [0.0; PARAM_COUNT];
    p[0] = 1.0;
    p[1] = 0.0;
    p[2] = 0.75;
    p[3] = 0.5;
    p[4] = 0.0;
    p[5] = 0.2;
    p[6] = 0.5;
    p[7] = 0.0;
    p[8] = 0.0;
    p[9] = 0.5;
    p[10] = 0.0;
    p[11] = 0.0;
    p[12] = 1.0;
    p[13] = 0.0;
    p[14] = 0.5;
    p[15] = 0.0;
    p[16] = 0.0;
    p[17] = 0.01;
    p[18] = 0.4;
    p[19] = 0.5;
    p[20] = 0.3;
    p[21] = 0.0;
    p[22] = 0.25;
    p[23] = 0.5;
    p[24] = 0.0;
    p[25] = 0.0;
    p[26] = 0.15;
    p[27] = 0.5;
    p[28] = 1.0;
    p[29] = 0.0;
    p[30] = 0.3;
    p[31] = 0.5;
    p[32] = 0.35;
    p[33] = 0.5;
    p[34] = 0.0;

    let mut k = 0;
    while k < 6 {
        let b = 35 + k * 7;
        p[b] = if k == 0 { 0.28 } else { 0.0 };
        p[b + 1] = 0.08;
        p[b + 2] = 0.5;
        p[b + 3] = if k == 0 { 0.85 } else { 0.0 };
        p[b + 4] = 0.01;
        p[b + 5] = 0.5;
        p[b + 6] = 0.25;
        k += 1;
    }
    p
}

const RATIOS: [f32; 13] = [
    0.5, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 12.0, 16.0,
];

const MAX_VOICES: usize = 8;
const MAX_UNISON: usize = 6;

pub struct Biohazard {
    sample_rate: f32,
    params: [f32; PARAM_COUNT],
    last_preset: usize,
    voices: [Voice; MAX_VOICES],
    held: [Option<f32>; 128],
    last_note: Option<f32>,
    serial: u64,
    bend: f32,
    wheel: f32,
    tempo_bpm: f32,
    lfo1_phase: f64,
    lfo2_phase: f64,
    chorus_buf: [Vec<f32>; 2],
    chorus_pos: usize,
    chorus_phase: f64,
    delay_buf: [Vec<f32>; 2],
    delay_pos: usize,
    delay_lp: [f32; 2],
    rng: u32,
}
impl Biohazard {
    pub fn new(sample_rate: f32) -> Self {
        let sr = if sample_rate.is_finite() && sample_rate > 0.0 {
            sample_rate
        } else {
            44_100.0
        };
        let chorus_len = (sr * 0.04) as usize + 4;
        let delay_len = (sr * 2.0) as usize + 4;
        let mut s = Self {
            sample_rate: sr,
            params: DEFAULTS,
            last_preset: 0,
            voices: std::array::from_fn(|i| Voice::new(i as u32 + 1)),
            held: [None; 128],
            last_note: None,
            serial: 0,
            bend: 0.5,
            wheel: 0.0,
            tempo_bpm: 120.0,
            lfo1_phase: 0.0,
            lfo2_phase: 0.0,
            chorus_buf: [vec![0.0; chorus_len], vec![0.0; chorus_len]],
            chorus_pos: 0,
            chorus_phase: 0.0,
            delay_buf: [vec![0.0; delay_len], vec![0.0; delay_len]],
            delay_pos: 0,
            delay_lp: [0.0; 2],
            rng: 0x1234_5678,
        };
        s.apply_preset(0);
        s
    }

    pub fn apply_preset(&mut self, idx: usize) {
        let idx = idx.min(PRESET_NAMES.len() - 1);
        let enable = self.params[0];
        let preset_val = self.params[1];
        let mut p = make_defaults();
        p[0] = enable;
        p[1] = preset_val;

        match idx {
            0 => {}
            1 => {
                p[4] = 0.35;
                p[5] = 0.22;
                p[8] = 1.0;
                p[7] = 0.12;
                p[10] = 0.25;
                p[12] = 0.42;
                p[13] = 0.35;
                p[14] = 0.78;
                p[18] = 0.32;
                p[19] = 0.15;
                p[35] = 0.28;
                p[42] = 0.42;
                p[43] = 0.0;
                p[45] = 0.65;
            }
            2 => {
                p[8] = 1.0;
                p[10] = 0.35;
                p[12] = 0.68;
                p[13] = 0.45;
                p[14] = 0.72;
                p[35] = 0.0;
                p[42] = 0.0;
                p[43] = 0.16;
                p[47] = 0.28;
                p[77] = 0.68;
                p[78] = 0.35;
            }
            3 => {
                p[8] = 1.0;
                p[10] = 0.45;
                p[12] = 0.58;
                p[13] = 0.55;
                p[35] = 0.0;
                p[43] = 0.25;
                p[77] = 0.82;
                p[79] = 0.48;
                p[50] = 0.33;
            }
            4 => {
                p[4] = 0.45;
                p[5] = 0.28;
                p[8] = 1.0;
                p[10] = 0.55;
                p[12] = 0.38;
                p[13] = 0.48;
                p[14] = 0.85;
                p[35] = 0.28;
                p[42] = 0.28;
                p[43] = 0.0;
                p[45] = 0.8;
                p[77] = 0.42;
            }
            5 => {
                p[10] = 0.62;
                p[11] = 0.5;
                p[12] = 0.52;
                p[13] = 0.72;
                p[23] = 0.78;
                p[22] = 0.48;
                p[77] = 0.75;
                p[78] = 0.65;
            }
            6 => {
                p[4] = 0.5;
                p[5] = 0.32;
                p[10] = 0.5;
                p[12] = 0.55;
                p[13] = 0.6;
                p[14] = 0.8;
                p[35] = 0.42;
                p[43] = 0.16;
                p[77] = 0.72;
                p[80] = 0.45;
            }
            7 => {
                p[8] = 1.0;
                p[7] = 0.25;
                p[12] = 0.35;
                p[13] = 0.78;
                p[14] = 0.88;
                p[17] = 0.18;
                p[18] = 0.35;
                p[35] = 0.0;
                p[77] = 0.52;
            }
            8 => {
                p[8] = 1.0;
                p[7] = 0.18;
                p[10] = 0.48;
                p[12] = 0.32;
                p[13] = 0.85;
                p[14] = 0.92;
                p[18] = 0.28;
                p[19] = 0.0;
                p[35] = 0.28;
                p[77] = 0.35;
            }
            9 => {
                p[8] = 1.0;
                p[12] = 0.28;
                p[35] = 0.0;
                p[36] = 0.0;
                p[77] = 0.22;
            }
            10..=15 => {
                let k = idx - 10;
                p[4] = 0.72;
                p[5] = 0.34 + 0.04 * k as f32;
                p[6] = 0.85;
                p[10] = 0.32 + 0.08 * k as f32;
                p[12] = 0.78;
                p[13] = 0.28;
                p[29] = 0.35;
                p[34] = 0.32;
                p[35] = 0.28;
                p[42] = 0.42;
                p[44] = 0.62;
                p[45] = 0.75;
                p[77] = 0.38 + 0.1 * k as f32;
                if k == 4 {
                    p[40] = 0.22;
                    p[41] = 0.15;
                    p[12] = 0.45;
                    p[14] = 0.85;
                    p[18] = 0.24;
                }
            }
            16..=18 => {
                let k = idx - 15;
                p[4] = 0.85;
                p[5] = 0.42;
                p[6] = 0.95;
                p[12] = if k == 2 { 0.48 } else { 0.72 };
                p[13] = 0.25;
                p[29] = 0.65;
                p[34] = 0.48;
                p[35] = if k == 1 { 0.0 } else { 0.14 };
                p[39] = 0.58;
                p[41] = 0.68;
                p[42] = 0.0;
                p[43] = 0.25;
                p[45] = 0.55;
                p[46] = 0.62;
                p[48] = 0.72;
                p[77] = 0.45;
                p[80] = 0.35;
            }
            19..=24 => {
                let k = idx - 18;
                p[4] = 0.9;
                p[5] = 0.55;
                p[6] = 1.0;
                p[11] = if k % 2 == 1 { 0.5 } else { 0.0 };
                p[12] = 0.55;
                p[13] = 0.52;
                p[22] = 0.18;
                p[23] = 0.76;
                p[26] = 0.32;
                p[27] = 0.74;
                p[28] = 0.5;
                p[29] = 0.7;
                p[32] = 0.62;
                p[34] = 0.65;
                p[35] = 0.88;
                p[39] = 0.65;
                p[41] = 0.78;
                p[43] = 0.42;
                p[77] = 0.78;
                p[79] = 0.55;
                p[81] = 0.62;
            }
            25..=27 => {
                let k = idx - 24;
                p[12] = 0.82;
                p[29] = 0.32;
                p[34] = 0.28;
                p[35] = 0.0;
                p[40] = 0.55;
                p[41] = 0.35;
                p[43] = if k == 1 { 0.66 } else { 0.16 };
                p[47] = 0.24;
                p[77] = if k == 1 { 0.65 } else { 0.42 };
            }
            _ => {
                p[10] = 0.45;
                p[12] = 0.72;
                p[13] = 0.4;
                p[22] = 0.65;
                p[23] = 0.8;
                p[24] = 1.0;
                p[34] = 0.52;
                p[40] = 0.25;
                p[41] = 0.22;
                p[43] = 0.5;
                p[77] = 0.85;
                p[87] = 0.6;
            }
        }
        self.params = p;
    }

    fn unison_count(&self) -> usize {
        ((self.params[4] * 5.0).round() as usize + 1).clamp(1, MAX_UNISON)
    }

    fn start_note(&mut self, key: u8, velocity: f32, pan: f32) {
        let mono = self.params[8] > 0.5;
        let idx = if mono {
            0
        } else {
            self.voices
                .iter()
                .position(|v| !v.active)
                .unwrap_or_else(|| {
                    (0..MAX_VOICES)
                        .min_by_key(|&i| self.voices[i].age)
                        .unwrap_or(0)
                })
        };
        self.serial += 1;
        let glide_s = self.params[7].powi(2) * 0.8;
        let from_note = if glide_s > 0.001 {
            self.last_note.unwrap_or(key as f32)
        } else {
            key as f32
        };
        let v = &mut self.voices[idx];
        let retrigger = !mono || !v.active;
        v.active = true;
        v.note = key;
        v.target_pitch = key as f32;
        if retrigger {
            v.current_pitch = from_note;
        }
        v.velocity = velocity;
        v.pan = pan;
        v.age = self.serial;
        if retrigger {
            for k in 0..6 {
                v.op_env[k] = 0.0;
                v.op_stage[k] = EnvStage::Attack;
                v.op_last[k] = 0.0;
                for u in 0..MAX_UNISON {
                    v.phases[k][u] = (u as f64) * 0.1618;
                }
            }
            v.flt_env = 0.0;
            v.flt_stage = EnvStage::Attack;
        }
        self.last_note = Some(key as f32);
    }
          }
          impl Instrument for Biohazard {
    fn set_parameter(&mut self, index: usize, value: f32) {
        if index >= PARAM_COUNT || !value.is_finite() {
            return;
        }
        let val = value.clamp(0.0, 1.0);
        self.params[index] = val;
        if index == 1 {
            let max_idx = (PRESET_NAMES.len() - 1) as f32;
            let preset_idx = (val * max_idx).round() as usize;
            if preset_idx != self.last_preset {
                self.last_preset = preset_idx;
                self.apply_preset(preset_idx);
            }
        }
    }

    fn note_on(&mut self, key: u8, velocity: f32, pan: f32) {
        let key = key.min(127);
        self.held[key as usize] = Some(velocity);
        self.start_note(key, velocity, pan);
    }

    fn note_off(&mut self, key: u8) {
        let key = key.min(127);
        self.held[key as usize] = None;
        let mono = self.params[8] > 0.5;
        if mono {
            if self.voices[0].active && self.voices[0].note == key {
                if let Some(prev) = (0..128u8).rev().find(|&k| self.held[k as usize].is_some()) {
                    let vel = self.held[prev as usize].unwrap_or(0.8);
                    self.start_note(prev, vel, self.voices[0].pan);
                } else {
                    self.voices[0].release();
                }
            }
        } else {
            for v in &mut self.voices {
                if v.active && v.note == key {
                    v.release();
                }
            }
        }
    }

    fn all_notes_off(&mut self) {
        self.held = [None; 128];
        for v in &mut self.voices {
            v.release();
        }
    }

    fn reset(&mut self) {
        self.held = [None; 128];
        self.last_note = None;
        for v in &mut self.voices {
            v.active = false;
            v.svf = [[0.0; 2]; 2];
        }
        for ch in &mut self.chorus_buf {
            ch.fill(0.0);
        }
        for ch in &mut self.delay_buf {
            ch.fill(0.0);
        }
        self.delay_lp = [0.0; 2];
    }

    fn process(&mut self, left: &mut [f32], right: &mut [f32], context: ProcessContext) {
        if context.tempo_bpm.is_finite() && context.tempo_bpm > 0.0 {
            self.tempo_bpm = context.tempo_bpm;
        }
        let sr = self.sample_rate;
        let unison = self.unison_count();
        let detune_amt = self.params[5].powi(2) * 0.45;
        let spread = self.params[6];
        let transpose = (self.params[9] * 48.0 - 24.0).round();
        let bend_st = (self.bend * 2.0 - 1.0) * 2.0;
        let drive = 1.0 + self.params[10].powi(2) * 18.0;
        let drive_norm = 1.0 / drive.tanh();
        let master_gain = self.params[2].powi(2) * 0.45;
        let master_pan = self.params[3];

        let lfo1_hz = 0.05 + self.params[22].powi(2) * 18.0;
        let lfo1_amt = (self.params[23] * 2.0 - 1.0) + self.wheel * 0.5;
        let lfo1_dest = (self.params[24] * 2.0).round() as usize;

        let lfo2_hz = 0.05 + self.params[26].powi(2) * 18.0;
        let lfo2_amt = self.params[27] * 2.0 - 1.0;
        let lfo2_dest = (self.params[28] * 2.0).round() as usize;

        let mut op_wave = [0usize; 6];
        let mut op_ratio = [1.0f32; 6];
        let mut op_level = [0.0f32; 6];
        let mut op_atk = [0.0f32; 6];
        let mut op_dec = [0.0f32; 6];
        let mut op_rel = [0.0f32; 6];
        for k in 0..6 {
            let b = 35 + k * 7;
            op_wave[k] = (self.params[b] * 7.0).round() as usize;
            let r_idx = ((self.params[b + 1] * 12.0).round() as usize).min(12);
            let fine_cents = (self.params[b + 2] * 2.0 - 1.0) * 50.0;
            op_ratio[k] = RATIOS[r_idx] * (fine_cents / 1200.0).exp2();
            op_level[k] = self.params[b + 3].powi(2);
            op_atk[k] = 1.0 / ((0.002 + self.params[b + 4].powi(3) * 4.0) * sr);
            op_dec[k] = 1.0 / ((0.01 + self.params[b + 5].powi(3) * 6.0) * sr);
            op_rel[k] = 1.0 / ((0.01 + self.params[b + 6].powi(3) * 6.0) * sr);
        }

        let fm_2_1 = self.params[77].powi(2) * 6.0;
        let fm_2_2 = self.params[78].powi(2) * 2.5;
        let fm_3_2 = self.params[79].powi(2) * 6.0;
        let fm_3_1 = self.params[80].powi(2) * 6.0;
        let fm_4_3 = self.params[81].powi(2) * 6.0;
        let fm_4_1 = self.params[82].powi(2) * 6.0;
        let fm_5_4 = self.params[83].powi(2) * 6.0;
        let fm_5_1 = self.params[84].powi(2) * 6.0;
        let fm_6_5 = self.params[85].powi(2) * 6.0;
        let fm_6_1 = self.params[86].powi(2) * 6.0;
        let fm_1_1 = self.params[87].powi(2) * 2.5;
        let fm_6_6 = self.params[88].powi(2) * 2.5;

        let flt_type = (self.params[11] * 2.0).round() as usize;
        let base_cutoff = self.params[12];
        let reso = self.params[13] * 0.92;
        let flt_env_amt = self.params[14] * 2.0 - 1.0;
        let flt_kbd = self.params[15];
        let flt_vel = self.params[16];
        let flt_a = 1.0 / ((0.002 + self.params[17].powi(3) * 4.0) * sr);
        let flt_d = 1.0 / ((0.01 + self.params[18].powi(3) * 5.0) * sr);
        let flt_s = self.params[19];
        let flt_r = 1.0 / ((0.01 + self.params[20].powi(3) * 5.0) * sr);

        let glide_s = self.params[7].powi(2) * 0.8;
        let glide_step = if glide_s > 0.001 {
            1.0 / (glide_s * sr)
        } else {
            1.0
        };

        let chorus_mix = self.params[29];
        let chorus_rate = 0.1 + self.params[30] * 4.0;
        let delay_beats = [0.25, 0.375, 0.5, 0.75, 1.0][((self.params[31] * 4.0).round() as usize).min(4)];
        let delay_samples = ((delay_beats * 60.0 / self.tempo_bpm * sr) as usize)
            .clamp(1, self.delay_buf[0].len() - 2);
        let delay_fb = self.params[32] * 0.88;
        let delay_filt = self.params[33];
        let delay_mix = self.params[34].powi(2);

        let frames = left.len().min(right.len());
        for i in 0..frames {
            let lfo1 = (self.lfo1_phase * TAU).sin() as f32 * lfo1_amt;
            let lfo2 = (self.lfo2_phase * TAU).sin() as f32 * lfo2_amt;
            self.lfo1_phase = (self.lfo1_phase + f64::from(lfo1_hz / sr)).fract();
            self.lfo2_phase = (self.lfo2_phase + f64::from(lfo2_hz / sr)).fract();

            let mut mod_cutoff = 0.0;
            let mut mod_pitch = 0.0;
            let mut mod_fm = 1.0;
            for (dest, val) in [(lfo1_dest, lfo1), (lfo2_dest, lfo2)] {
                match dest {
                    0 => mod_cutoff += val * 0.45,
                    1 => mod_pitch += val * 2.0,
                    _ => mod_fm = (mod_fm + val * 0.8).max(0.0),
                }
            }

            let mut sum_l = 0.0;
            let mut sum_r = 0.0;

            for v in &mut self.voices {
                if !v.active {
                    continue;
                }
                if v.current_pitch < v.target_pitch {
                    v.current_pitch = (v.current_pitch + glide_step * 12.0).min(v.target_pitch);
                } else if v.current_pitch > v.target_pitch {
                    v.current_pitch = (v.current_pitch - glide_step * 12.0).max(v.target_pitch);
                }

                                let mut any_alive = false;
                for k in 0..6 {
                    match v.op_stage[k] {
                        EnvStage::Attack => {
                            v.op_env[k] += op_atk[k];
                            if v.op_env[k] >= 1.0 {
                                v.op_env[k] = 1.0;
                                v.op_stage[k] = EnvStage::Decay;
                            }
                            any_alive = true;
                        }
                        EnvStage::Decay => {
                            v.op_env[k] = (v.op_env[k] - op_dec[k] * 0.5).max(0.35);
                            any_alive = true;
                        }
                        EnvStage::Release => {
                            v.op_env[k] = (v.op_env[k] - op_rel[k]).max(0.0);
                            if v.op_env[k] > 0.0001 {
                                any_alive = true;
                            }
                        }
                    }
                }
                if !any_alive {
                    v.active = false;
                    continue;
                }
                

                match v.flt_stage {
                    EnvStage::Attack => {
                        v.flt_env += flt_a;
                        if v.flt_env >= 1.0 {
                            v.flt_env = 1.0;
                            v.flt_stage = EnvStage::Decay;
                        }
                    }
                    EnvStage::Decay => {
                        v.flt_env = (v.flt_env - flt_d).max(flt_s);
                    }
                    EnvStage::Release => {
                        v.flt_env = (v.flt_env - flt_r).max(0.0);
                    }
                }

                let base_freq = 440.0
                    * ((v.current_pitch - 69.0 + transpose + bend_st + mod_pitch) / 12.0).exp2();

                let mut voice_l = 0.0;
                let mut voice_r = 0.0;
                let uni_norm = 1.0 / (unison as f32).sqrt();

                for u in 0..unison {
                    let u_pos = if unison == 1 {
                        0.0
                    } else {
                        (u as f32 / (unison - 1) as f32) * 2.0 - 1.0
                    };
                    let u_freq = base_freq * (u_pos * detune_amt).exp2();
                    let mut op_out = [0.0f32; 6];

                    let inc6 = f64::from(u_freq * op_ratio[5] / sr);
                    let ph6 = (v.phases[5][u] + f64::from(v.op_last[5] * fm_6_6)).fract();
                    op_out[5] = eval_wave(op_wave[5], ph6, &mut self.rng) * v.op_env[5];
                    v.phases[5][u] = (v.phases[5][u] + inc6).fract();

                    let inc5 = f64::from(u_freq * op_ratio[4] / sr);                    let ph5 = (v.phases[4][u] + f64::from(op_out[5] * fm_6_5 * mod_fm)).fract();
                    op_out[4] = eval_wave(op_wave[4], ph5, &mut self.rng) * v.op_env[4];
                    v.phases[4][u] = (v.phases[4][u] + inc5).fract();

                    let inc4 = f64::from(u_freq * op_ratio[3] / sr);
                    let ph4 = (v.phases[3][u] + f64::from(op_out[4] * fm_5_4 * mod_fm)).fract();
                    op_out[3] = eval_wave(op_wave[3], ph4, &mut self.rng) * v.op_env[3];
                    v.phases[3][u] = (v.phases[3][u] + inc4).fract();

                    let inc3 = f64::from(u_freq * op_ratio[2] / sr);
                    let ph3 = (v.phases[2][u] + f64::from(op_out[3] * fm_4_3 * mod_fm)).fract();
                    op_out[2] = eval_wave(op_wave[2], ph3, &mut self.rng) * v.op_env[2];
                    v.phases[2][u] = (v.phases[2][u] + inc3).fract();

                    let inc2 = f64::from(u_freq * op_ratio[1] / sr);
                    let mod2 = (op_out[2] * fm_3_2 + v.op_last[1] * fm_2_2) * mod_fm;
                    let ph2 = (v.phases[1][u] + f64::from(mod2)).fract();
                    op_out[1] = eval_wave(op_wave[1], ph2, &mut self.rng) * v.op_env[1];
                    v.phases[1][u] = (v.phases[1][u] + inc2).fract();

                    let inc1 = f64::from(u_freq * op_ratio[0] / sr);
                    let mod1 = (op_out[1] * fm_2_1
                        + op_out[2] * fm_3_1
                        + op_out[3] * fm_4_1
                        + op_out[4] * fm_5_1
                        + op_out[5] * fm_6_1
                        + v.op_last[0] * fm_1_1)
                        * mod_fm;
                    let ph1 = (v.phases[0][u] + f64::from(mod1)).fract();
                    op_out[0] = eval_wave(op_wave[0], ph1, &mut self.rng) * v.op_env[0];
                    v.phases[0][u] = (v.phases[0][u] + inc1).fract();

                    if u == 0 {
                        v.op_last = op_out;
                    }

                    let mut carrier_sum = 0.0;
                    for k in 0..6 {
                        carrier_sum += op_out[k] * op_level[k];
                    }

                    let pan_u = (0.5 + u_pos * spread * 0.45).clamp(0.0, 1.0);
                    voice_l += carrier_sum * (1.0 - pan_u).sqrt();
                    voice_r += carrier_sum * pan_u.sqrt();
                }

                voice_l *= uni_norm * v.velocity;
                voice_r *= uni_norm * v.velocity;

                let cut_norm = (base_cutoff
                    + v.flt_env * flt_env_amt * 0.65
                    + ((v.current_pitch - 60.0) / 60.0) * flt_kbd * 0.5
                    + v.velocity * flt_vel * 0.3
                    + mod_cutoff)
                    .clamp(0.02, 0.99);
                let fc = 25.0 * (800.0f32).powf(cut_norm);
                let f = (2.0 * (std::f32::consts::PI * fc / sr).sin()).clamp(0.001, 0.95);
                let q = (1.0 - reso).max(0.08);

                let (fl, fr) = (
                    svf_step(&mut v.svf[0], voice_l, f, q, flt_type),
                    svf_step(&mut v.svf[1], voice_r, f, q, flt_type),
                );

                let vp_l = (2.0 - 2.0 * v.pan).min(1.0);
                let vp_r = (2.0 * v.pan).min(1.0);
                sum_l += fl * vp_l;
                sum_r += fr * vp_r;
                        }
            
                              if self.params[10] > 0.005 {
                sum_l = (sum_l * drive).tanh() * drive_norm;
                sum_r = (sum_r * drive).tanh() * drive_norm;
            }

            if chorus_mix > 0.005 {
                let clen = self.chorus_buf[0].len();
                self.chorus_buf[0][self.chorus_pos] = sum_l;
                self.chorus_buf[1][self.chorus_pos] = sum_r;
                let lfo_c = (self.chorus_phase * TAU).sin() as f32;
                self.chorus_phase = (self.chorus_phase + f64::from(chorus_rate / sr)).fract();
                let d1 = ((0.012 + 0.005 * lfo_c) * sr) as usize;
                let d2 = ((0.012 - 0.005 * lfo_c) * sr) as usize;
                let c_l = self.chorus_buf[0][(self.chorus_pos + clen - d1.min(clen - 1)) % clen];
                let c_r = self.chorus_buf[1][(self.chorus_pos + clen - d2.min(clen - 1)) % clen];
                self.chorus_pos = (self.chorus_pos + 1) % clen;
                sum_l += c_l * chorus_mix * 0.6;
                sum_r += c_r * chorus_mix * 0.6;
            }

            if delay_mix > 0.002 {
                let dlen = self.delay_buf[0].len();
                let read_idx = (self.delay_pos + dlen - delay_samples) % dlen;
                let dl = self.delay_buf[0][read_idx];
                let dr = self.delay_buf[1][read_idx];
                let coeff = 0.08 + delay_filt * 0.85;
                self.delay_lp[0] += (dl - self.delay_lp[0]) * coeff;
                self.delay_lp[1] += (dr - self.delay_lp[1]) * coeff;
                self.delay_buf[0][self.delay_pos] = sum_l + self.delay_lp[0] * delay_fb;
                self.delay_buf[1][self.delay_pos] = sum_r + self.delay_lp[1] * delay_fb;
                self.delay_pos = (self.delay_pos + 1) % dlen;
                sum_l += self.delay_lp[0] * delay_mix;
                sum_r += self.delay_lp[1] * delay_mix;
            }

            let out_l = sum_l * master_gain * (2.0 - 2.0 * master_pan).min(1.0);
            let out_r = sum_r * master_gain * (2.0 * master_pan).min(1.0);
            left[i] += out_l;
            right[i] += out_r;
        }
    }

    fn set_tempo_bpm(&mut self, bpm: f32) {
        if bpm.is_finite() && bpm > 0.0 {
            self.tempo_bpm = bpm;
        }
    }

    fn set_controller(&mut self, index: usize, value: f32) {
        match index {
            4 => self.bend = value.clamp(0.0, 1.0),
            8 => self.wheel = value.clamp(0.0, 1.0),
            _ => {}
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum EnvStage {
    Attack,
    Decay,
    Release,
}

#[derive(Clone, Copy)]
struct Voice {
    active: bool,
    note: u8,
    current_pitch: f32,
    target_pitch: f32,
    velocity: f32,
    pan: f32,
    age: u64,
    phases: [[f64; MAX_UNISON]; 6],
    op_env: [f32; 6],
    op_stage: [EnvStage; 6],
    op_last: [f32; 6],
    flt_env: f32,
    flt_stage: EnvStage,
    svf: [[f32; 2]; 2],
}

impl Voice {
    fn new(_seed: u32) -> Self {
        Self {
            active: false,
            note: 60,
            current_pitch: 60.0,
            target_pitch: 60.0,
            velocity: 0.0,
            pan: 0.5,
            age: 0,
            phases: [[0.0; MAX_UNISON]; 6],
            op_env: [0.0; 6],
            op_stage: [EnvStage::Release; 6],
            op_last: [0.0; 6],
            flt_env: 0.0,
            flt_stage: EnvStage::Release,
            svf: [[0.0; 2]; 2],
        }
    }

    fn release(&mut self) {
        for s in &mut self.op_stage {
            *s = EnvStage::Release;
        }
        self.flt_stage = EnvStage::Release;
    }
}

fn eval_wave(wave: usize, phase: f64, rng: &mut u32) -> f32 {
    let p = phase.rem_euclid(1.0) as f32;
    match wave {
        0 => (p * std::f32::consts::TAU).sin(),
        1 => {
            if p < 0.5 {
                4.0 * p - 1.0
            } else {
                3.0 - 4.0 * p
            }
        }
        2 => 2.0 * p - 1.0,
        3 => {
            if p < 0.5 {
                1.0
            } else {
                -1.0
            }
        }
        4 => {
            if p < 0.25 {
                1.0
            } else {
                -1.0
            }
        }
        5 => (p * std::f32::consts::PI).sin() * 2.0 - 1.0,
        6 => {
            let s1 = (p * std::f32::consts::TAU).sin();
            let s2 = (p * 2.0 * std::f32::consts::TAU).sin() * 0.5;
            (s1 + s2) * 0.75
        }
        _ => {
            *rng ^= *rng << 13;
            *rng ^= *rng >> 17;
            *rng ^= *rng << 5;
            ((*rng >> 8) as f32 / (1 << 23) as f32) - 1.0
        }
    }
}

fn svf_step(state: &mut [f32; 2], input: f32, f: f32, q: f32, kind: usize) -> f32 {
    let lp = state[0] + f * state[1];
    let hp = input - lp - q * state[1];
    let bp = f * hp + state[0];
    state[0] = lp;
    state[1] = bp;
    match kind {
        1 => bp,
        2 => hp,
        _ => lp,
    }
}
      
