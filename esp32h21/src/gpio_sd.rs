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
    #[doc = "0x00 - Clock Gating Configure Register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - MISC Register"]
    #[inline(always)]
    pub const fn sigmadelta_misc(self) -> SIGMADELTA_MISC {
        unsafe { <SIGMADELTA_MISC>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08..0x18 - Duty Cycle Configure Register of SDM%s"]
    #[inline(always)]
    pub const fn sigmadelta(self, n: usize) -> SIGMADELTA {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <SIGMADELTA>::from_ptr(self.ptr.wrapping_add(8 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x08..0x18 - Duty Cycle Configure Register of SDM%s"]
    #[inline(always)]
    pub fn sigmadelta_iter(self) -> crate::ArrayIter<SIGMADELTA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(8), 4, 4) }
    }
    #[doc = "0x58 - PAD Compare configure Register"]
    #[inline(always)]
    pub const fn pad_comp_config_0(self) -> PAD_COMP_CONFIG_0 {
        unsafe { <PAD_COMP_CONFIG_0>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - Zero Detect filter Register"]
    #[inline(always)]
    pub const fn pad_comp_filter_0(self) -> PAD_COMP_FILTER_0 {
        unsafe { <PAD_COMP_FILTER_0>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0xd8..0xf8 - Glitch Filter Configure Register of Channel%s"]
    #[inline(always)]
    pub const fn glitch_filter_ch(self, n: usize) -> GLITCH_FILTER_CH {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <GLITCH_FILTER_CH>::from_ptr(self.ptr.wrapping_add(216 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xd8..0xf8 - Glitch Filter Configure Register of Channel%s"]
    #[inline(always)]
    pub fn glitch_filter_ch_iter(self) -> crate::ArrayIter<GLITCH_FILTER_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(216), 4, 8) }
    }
    #[doc = "0x118..0x138 - Etm Config register of Channel%s"]
    #[inline(always)]
    pub const fn etm_event_ch_cfg(self, n: usize) -> ETM_EVENT_CH_CFG {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <ETM_EVENT_CH_CFG>::from_ptr(self.ptr.wrapping_add(280 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x118..0x138 - Etm Config register of Channel%s"]
    #[inline(always)]
    pub fn etm_event_ch_cfg_iter(self) -> crate::ArrayIter<ETM_EVENT_CH_CFG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(280), 4, 8) }
    }
    #[doc = "0x158 - Etm Configure Register to decide which GPIO been chosen"]
    #[inline(always)]
    pub const fn etm_task_p0_cfg(self) -> ETM_TASK_P0_CFG {
        unsafe { <ETM_TASK_P0_CFG>::from_ptr(self.ptr.wrapping_add(344).cast()) }
    }
    #[doc = "0x15c - Etm Configure Register to decide which GPIO been chosen"]
    #[inline(always)]
    pub const fn etm_task_p1_cfg(self) -> ETM_TASK_P1_CFG {
        unsafe { <ETM_TASK_P1_CFG>::from_ptr(self.ptr.wrapping_add(348).cast()) }
    }
    #[doc = "0x160 - Etm Configure Register to decide which GPIO been chosen"]
    #[inline(always)]
    pub const fn etm_task_p2_cfg(self) -> ETM_TASK_P2_CFG {
        unsafe { <ETM_TASK_P2_CFG>::from_ptr(self.ptr.wrapping_add(352).cast()) }
    }
    #[doc = "0x164 - Etm Configure Register to decide which GPIO been chosen"]
    #[inline(always)]
    pub const fn etm_task_p3_cfg(self) -> ETM_TASK_P3_CFG {
        unsafe { <ETM_TASK_P3_CFG>::from_ptr(self.ptr.wrapping_add(356).cast()) }
    }
    #[doc = "0x168 - Etm Configure Register to decide which GPIO been chosen"]
    #[inline(always)]
    pub const fn etm_task_p4_cfg(self) -> ETM_TASK_P4_CFG {
        unsafe { <ETM_TASK_P4_CFG>::from_ptr(self.ptr.wrapping_add(360).cast()) }
    }
    #[doc = "0x16c - Etm Configure Register to decide which GPIO been chosen"]
    #[inline(always)]
    pub const fn etm_task_p5_cfg(self) -> ETM_TASK_P5_CFG {
        unsafe { <ETM_TASK_P5_CFG>::from_ptr(self.ptr.wrapping_add(364).cast()) }
    }
    #[doc = "0x1d0 - GPIO_EXT interrupt raw register"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(464).cast()) }
    }
    #[doc = "0x1d4 - GPIO_EXT interrupt masked register"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(468).cast()) }
    }
    #[doc = "0x1d8 - GPIO_EXT interrupt enable register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(472).cast()) }
    }
    #[doc = "0x1dc - GPIO_EXT interrupt clear register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(476).cast()) }
    }
    #[doc = "0x1e0 - Clock Output Configuration Register"]
    #[inline(always)]
    pub const fn pin_ctrl(self) -> PIN_CTRL {
        unsafe { <PIN_CTRL>::from_ptr(self.ptr.wrapping_add(480).cast()) }
    }
    #[doc = "0x1fc - Version Control Register"]
    #[inline(always)]
    pub const fn version(self) -> VERSION {
        unsafe { <VERSION>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
}
#[doc = "Clock Gating Configure Register\n\nRead-write, reset value `0`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "Clock Gating Configure Register"]
pub mod clock_gate;
#[doc = "MISC Register\n\nRead-write, reset value `0`. Fields: [`R`](sigmadelta_misc::R), [`W`](sigmadelta_misc::W)."]
pub type SIGMADELTA_MISC = crate::Reg<sigmadelta_misc::SIGMADELTA_MISC_SPEC>;
#[doc = "MISC Register"]
pub mod sigmadelta_misc;
#[doc = "Duty Cycle Configure Register of SDM%s\n\nRead-write, reset value `0xff00`. Fields: [`R`](sigmadelta::R), [`W`](sigmadelta::W)."]
pub type SIGMADELTA = crate::Reg<sigmadelta::SIGMADELTA_SPEC>;
#[doc = "Duty Cycle Configure Register of SDM%s"]
pub mod sigmadelta;
#[doc = "PAD Compare configure Register\n\nRead-write, reset value `0`. Fields: [`R`](pad_comp_config_0::R), [`W`](pad_comp_config_0::W)."]
pub type PAD_COMP_CONFIG_0 = crate::Reg<pad_comp_config_0::PAD_COMP_CONFIG_0_SPEC>;
#[doc = "PAD Compare configure Register"]
pub mod pad_comp_config_0;
#[doc = "Zero Detect filter Register\n\nRead-write, reset value `0`. Fields: [`R`](pad_comp_filter_0::R), [`W`](pad_comp_filter_0::W)."]
pub type PAD_COMP_FILTER_0 = crate::Reg<pad_comp_filter_0::PAD_COMP_FILTER_0_SPEC>;
#[doc = "Zero Detect filter Register"]
pub mod pad_comp_filter_0;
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
#[doc = "GPIO_EXT interrupt raw register\n\nRead-only, reset value `0`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "GPIO_EXT interrupt raw register"]
pub mod int_raw;
#[doc = "GPIO_EXT interrupt masked register\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "GPIO_EXT interrupt masked register"]
pub mod int_st;
#[doc = "GPIO_EXT interrupt enable register\n\nRead-write, reset value `0x07`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "GPIO_EXT interrupt enable register"]
pub mod int_ena;
#[doc = "GPIO_EXT interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "GPIO_EXT interrupt clear register"]
pub mod int_clr;
#[doc = "Clock Output Configuration Register\n\nRead-write, reset value `0x1def`. Fields: [`R`](pin_ctrl::R), [`W`](pin_ctrl::W)."]
pub type PIN_CTRL = crate::Reg<pin_ctrl::PIN_CTRL_SPEC>;
#[doc = "Clock Output Configuration Register"]
pub mod pin_ctrl;
pub use crate::dma::{date as version, DATE as VERSION};
