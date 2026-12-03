#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00..0x10 - Duty Cycle Configure Register of SDM%s"]
    #[inline(always)]
    pub const fn sigmadelta(self, n: usize) -> SIGMADELTA {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <SIGMADELTA>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x10 - Duty Cycle Configure Register of SDM%s"]
    #[inline(always)]
    pub fn sigmadelta_iter(self) -> crate::ArrayIter<SIGMADELTA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 4) }
    }
    #[doc = "0x20 - Clock Gating Configure Register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - MISC Register"]
    #[inline(always)]
    pub const fn sigmadelta_misc(self) -> SIGMADELTA_MISC {
        unsafe { <SIGMADELTA_MISC>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - PAD Compare configure Register"]
    #[inline(always)]
    pub const fn pad_comp_config(self) -> PAD_COMP_CONFIG {
        unsafe { <PAD_COMP_CONFIG>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Zero Detect filter Register"]
    #[inline(always)]
    pub const fn pad_comp_filter(self) -> PAD_COMP_FILTER {
        unsafe { <PAD_COMP_FILTER>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30..0x50 - Glitch Filter Configure Register of Channel%s"]
    #[inline(always)]
    pub const fn glitch_filter_ch(self, n: usize) -> GLITCH_FILTER_CH {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <GLITCH_FILTER_CH>::from_ptr(self.ptr.wrapping_add(48 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x30..0x50 - Glitch Filter Configure Register of Channel%s"]
    #[inline(always)]
    pub fn glitch_filter_ch_iter(self) -> crate::ArrayIter<GLITCH_FILTER_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(48), 4, 8) }
    }
    #[doc = "0x60..0x80 - Etm Config register of Channel%s"]
    #[inline(always)]
    pub const fn etm_event_ch_cfg(self, n: usize) -> ETM_EVENT_CH_CFG {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <ETM_EVENT_CH_CFG>::from_ptr(self.ptr.wrapping_add(96 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x60..0x80 - Etm Config register of Channel%s"]
    #[inline(always)]
    pub fn etm_event_ch_cfg_iter(self) -> crate::ArrayIter<ETM_EVENT_CH_CFG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(96), 4, 8) }
    }
    #[doc = "0xa0 - Etm Configure Register to decide which GPIO been chosen"]
    #[inline(always)]
    pub const fn etm_task_p0_cfg(self) -> ETM_TASK_P0_CFG {
        unsafe { <ETM_TASK_P0_CFG>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - Etm Configure Register to decide which GPIO been chosen"]
    #[inline(always)]
    pub const fn etm_task_p1_cfg(self) -> ETM_TASK_P1_CFG {
        unsafe { <ETM_TASK_P1_CFG>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - Etm Configure Register to decide which GPIO been chosen"]
    #[inline(always)]
    pub const fn etm_task_p2_cfg(self) -> ETM_TASK_P2_CFG {
        unsafe { <ETM_TASK_P2_CFG>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - Etm Configure Register to decide which GPIO been chosen"]
    #[inline(always)]
    pub const fn etm_task_p3_cfg(self) -> ETM_TASK_P3_CFG {
        unsafe { <ETM_TASK_P3_CFG>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - Etm Configure Register to decide which GPIO been chosen"]
    #[inline(always)]
    pub const fn etm_task_p4_cfg(self) -> ETM_TASK_P4_CFG {
        unsafe { <ETM_TASK_P4_CFG>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - Etm Configure Register to decide which GPIO been chosen"]
    #[inline(always)]
    pub const fn etm_task_p5_cfg(self) -> ETM_TASK_P5_CFG {
        unsafe { <ETM_TASK_P5_CFG>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - Etm Configure Register to decide which GPIO been chosen"]
    #[inline(always)]
    pub const fn etm_task_p6_cfg(self) -> ETM_TASK_P6_CFG {
        unsafe { <ETM_TASK_P6_CFG>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xe0 - GPIOSD interrupt raw register"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - GPIOSD interrupt masked register"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - GPIOSD interrupt enable register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - GPIOSD interrupt clear register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xfc - Version Control Register"]
    #[inline(always)]
    pub const fn version(self) -> VERSION {
        unsafe { <VERSION>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "Duty Cycle Configure Register of SDM%s\n\nRead-write, reset value `0xff00`. Fields: [`R`](sigmadelta::R), [`W`](sigmadelta::W)."]
pub type SIGMADELTA = crate::Reg<sigmadelta::SIGMADELTA_SPEC>;
#[doc = "Duty Cycle Configure Register of SDM%s"]
pub mod sigmadelta;
#[doc = "Clock Gating Configure Register\n\nRead-write, reset value `0`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "Clock Gating Configure Register"]
pub mod clock_gate;
#[doc = "MISC Register\n\nRead-write, reset value `0`. Fields: [`R`](sigmadelta_misc::R), [`W`](sigmadelta_misc::W)."]
pub type SIGMADELTA_MISC = crate::Reg<sigmadelta_misc::SIGMADELTA_MISC_SPEC>;
#[doc = "MISC Register"]
pub mod sigmadelta_misc;
#[doc = "PAD Compare configure Register\n\nRead-write, reset value `0`. Fields: [`R`](pad_comp_config::R), [`W`](pad_comp_config::W)."]
pub type PAD_COMP_CONFIG = crate::Reg<pad_comp_config::PAD_COMP_CONFIG_SPEC>;
#[doc = "PAD Compare configure Register"]
pub mod pad_comp_config;
#[doc = "Zero Detect filter Register\n\nRead-write, reset value `0`. Fields: [`R`](pad_comp_filter::R), [`W`](pad_comp_filter::W)."]
pub type PAD_COMP_FILTER = crate::Reg<pad_comp_filter::PAD_COMP_FILTER_SPEC>;
#[doc = "Zero Detect filter Register"]
pub mod pad_comp_filter;
#[doc = "Glitch Filter Configure Register of Channel%s\n\nRead-write, reset value `0`. Fields: [`R`](glitch_filter_ch::R), [`W`](glitch_filter_ch::W)."]
pub type GLITCH_FILTER_CH = crate::Reg<glitch_filter_ch::GLITCH_FILTER_CH_SPEC>;
#[doc = "Glitch Filter Configure Register of Channel%s"]
pub mod glitch_filter_ch;
#[doc = "Etm Config register of Channel%s\n\nRead-write, reset value `0`. Fields: [`R`](etm_event_ch_cfg::R), [`W`](etm_event_ch_cfg::W)."]
pub type ETM_EVENT_CH_CFG = crate::Reg<etm_event_ch_cfg::ETM_EVENT_CH_CFG_SPEC>;
#[doc = "Etm Config register of Channel%s"]
pub mod etm_event_ch_cfg;
#[doc = "Etm Configure Register to decide which GPIO been chosen\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p0_cfg::R), [`W`](etm_task_p0_cfg::W)."]
pub type ETM_TASK_P0_CFG = crate::Reg<etm_task_p0_cfg::ETM_TASK_P0_CFG_SPEC>;
#[doc = "Etm Configure Register to decide which GPIO been chosen"]
pub mod etm_task_p0_cfg;
#[doc = "Etm Configure Register to decide which GPIO been chosen\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p1_cfg::R), [`W`](etm_task_p1_cfg::W)."]
pub type ETM_TASK_P1_CFG = crate::Reg<etm_task_p1_cfg::ETM_TASK_P1_CFG_SPEC>;
#[doc = "Etm Configure Register to decide which GPIO been chosen"]
pub mod etm_task_p1_cfg;
#[doc = "Etm Configure Register to decide which GPIO been chosen\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p2_cfg::R), [`W`](etm_task_p2_cfg::W)."]
pub type ETM_TASK_P2_CFG = crate::Reg<etm_task_p2_cfg::ETM_TASK_P2_CFG_SPEC>;
#[doc = "Etm Configure Register to decide which GPIO been chosen"]
pub mod etm_task_p2_cfg;
#[doc = "Etm Configure Register to decide which GPIO been chosen\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p3_cfg::R), [`W`](etm_task_p3_cfg::W)."]
pub type ETM_TASK_P3_CFG = crate::Reg<etm_task_p3_cfg::ETM_TASK_P3_CFG_SPEC>;
#[doc = "Etm Configure Register to decide which GPIO been chosen"]
pub mod etm_task_p3_cfg;
#[doc = "Etm Configure Register to decide which GPIO been chosen\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p4_cfg::R), [`W`](etm_task_p4_cfg::W)."]
pub type ETM_TASK_P4_CFG = crate::Reg<etm_task_p4_cfg::ETM_TASK_P4_CFG_SPEC>;
#[doc = "Etm Configure Register to decide which GPIO been chosen"]
pub mod etm_task_p4_cfg;
#[doc = "Etm Configure Register to decide which GPIO been chosen\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p5_cfg::R), [`W`](etm_task_p5_cfg::W)."]
pub type ETM_TASK_P5_CFG = crate::Reg<etm_task_p5_cfg::ETM_TASK_P5_CFG_SPEC>;
#[doc = "Etm Configure Register to decide which GPIO been chosen"]
pub mod etm_task_p5_cfg;
#[doc = "Etm Configure Register to decide which GPIO been chosen\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p6_cfg::R), [`W`](etm_task_p6_cfg::W)."]
pub type ETM_TASK_P6_CFG = crate::Reg<etm_task_p6_cfg::ETM_TASK_P6_CFG_SPEC>;
#[doc = "Etm Configure Register to decide which GPIO been chosen"]
pub mod etm_task_p6_cfg;
#[doc = "GPIOSD interrupt raw register\n\nRead-only, reset value `0`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "GPIOSD interrupt raw register"]
pub mod int_raw;
#[doc = "GPIOSD interrupt masked register\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "GPIOSD interrupt masked register"]
pub mod int_st;
#[doc = "GPIOSD interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "GPIOSD interrupt enable register"]
pub mod int_ena;
#[doc = "GPIOSD interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "GPIOSD interrupt clear register"]
pub mod int_clr;
pub use crate::dma::{date as version, DATE as VERSION};
