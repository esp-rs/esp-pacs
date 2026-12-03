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
    #[doc = "0x00 - PWM clock prescaler register."]
    #[inline(always)]
    pub const fn clk_cfg(self) -> CLK_CFG {
        unsafe { <CLK_CFG>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04..0x34 - Cluster TIMER%s, containing TIMER?_CFG0, TIMER?_CFG1, TIMER?_SYNC, TIMER?_STATUS"]
    #[inline(always)]
    pub const fn timer(self, n: usize) -> TIMER {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <TIMER>::from_ptr(self.ptr.wrapping_add(4 + n * 16).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x04..0x34 - Cluster TIMER%s, containing TIMER?_CFG0, TIMER?_CFG1, TIMER?_SYNC, TIMER?_STATUS"]
    #[inline(always)]
    pub fn timer_iter(self) -> crate::ArrayIter<TIMER> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4), 16, 3) }
    }
    #[doc = "0x34 - Synchronization input selection register for PWM timers."]
    #[inline(always)]
    pub const fn timer_synci_cfg(self) -> TIMER_SYNCI_CFG {
        unsafe { <TIMER_SYNCI_CFG>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - PWM operator's timer select register"]
    #[inline(always)]
    pub const fn operator_timersel(self) -> OPERATOR_TIMERSEL {
        unsafe { <OPERATOR_TIMERSEL>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c..0xe4 - Cluster CH%s, containing GEN?_STMP_CFG, GEN?_TSTMP_A, GEN?_TSTMP_B, GEN?_CFG0, GEN?_FORCE, GEN?_A, GEN?_B, DT?_CFG, DT?_FED_CFG, DT?_RED_CFG, CARRIER?_CFG, FH?_CFG0, FH?_CFG1, FH?_STATUS"]
    #[inline(always)]
    pub const fn ch(self, n: usize) -> CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <CH>::from_ptr(self.ptr.wrapping_add(60 + n * 56).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x3c..0xe4 - Cluster CH%s, containing GEN?_STMP_CFG, GEN?_TSTMP_A, GEN?_TSTMP_B, GEN?_CFG0, GEN?_FORCE, GEN?_A, GEN?_B, DT?_CFG, DT?_FED_CFG, DT?_RED_CFG, CARRIER?_CFG, FH?_CFG0, FH?_CFG1, FH?_STATUS"]
    #[inline(always)]
    pub fn ch_iter(self) -> crate::ArrayIter<CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(60), 56, 3) }
    }
    #[doc = "0xe4 - Fault detection configuration and status register"]
    #[inline(always)]
    pub const fn fault_detect(self) -> FAULT_DETECT {
        unsafe { <FAULT_DETECT>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - Capture timer configuration register"]
    #[inline(always)]
    pub const fn cap_timer_cfg(self) -> CAP_TIMER_CFG {
        unsafe { <CAP_TIMER_CFG>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - Capture timer sync phase register"]
    #[inline(always)]
    pub const fn cap_timer_phase(self) -> CAP_TIMER_PHASE {
        unsafe { <CAP_TIMER_PHASE>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0..0xfc - Capture channel %s configuration and enable"]
    #[inline(always)]
    pub const fn cap_ch_cfg(self, n: usize) -> CAP_CH_CFG {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <CAP_CH_CFG>::from_ptr(self.ptr.wrapping_add(240 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xf0..0xfc - Capture channel %s configuration and enable"]
    #[inline(always)]
    pub fn cap_ch_cfg_iter(self) -> crate::ArrayIter<CAP_CH_CFG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(240), 4, 3) }
    }
    #[doc = "0xfc..0x108 - Value of last capture on channel %s"]
    #[inline(always)]
    pub const fn cap_ch(self, n: usize) -> CAP_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <CAP_CH>::from_ptr(self.ptr.wrapping_add(252 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xfc..0x108 - Value of last capture on channel %s"]
    #[inline(always)]
    pub fn cap_ch_iter(self) -> crate::ArrayIter<CAP_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(252), 4, 3) }
    }
    #[doc = "0x108 - Last capture trigger edge information register"]
    #[inline(always)]
    pub const fn cap_status(self) -> CAP_STATUS {
        unsafe { <CAP_STATUS>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - Generator Update configuration register"]
    #[inline(always)]
    pub const fn update_cfg(self) -> UPDATE_CFG {
        unsafe { <UPDATE_CFG>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - Interrupt enable register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - Interrupt raw status register"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - Interrupt masked status register"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - Interrupt clear register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - Event enable register"]
    #[inline(always)]
    pub const fn evt_en(self) -> EVT_EN {
        unsafe { <EVT_EN>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x124 - Task enable register"]
    #[inline(always)]
    pub const fn task_en(self) -> TASK_EN {
        unsafe { <TASK_EN>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x128 - Event enable register2"]
    #[inline(always)]
    pub const fn evt_en2(self) -> EVT_EN2 {
        unsafe { <EVT_EN2>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x12c - Generator0 timer stamp E1 value register"]
    #[inline(always)]
    pub const fn op0_tstmp_e1(self) -> OP0_TSTMP_E1 {
        unsafe { <OP0_TSTMP_E1>::from_ptr(self.ptr.wrapping_add(300).cast()) }
    }
    #[doc = "0x130 - Generator0 timer stamp E2 value register"]
    #[inline(always)]
    pub const fn op0_tstmp_e2(self) -> OP0_TSTMP_E2 {
        unsafe { <OP0_TSTMP_E2>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x134 - Generator1 timer stamp E1 value register"]
    #[inline(always)]
    pub const fn op1_tstmp_e1(self) -> OP1_TSTMP_E1 {
        unsafe { <OP1_TSTMP_E1>::from_ptr(self.ptr.wrapping_add(308).cast()) }
    }
    #[doc = "0x138 - Generator1 timer stamp E2 value register"]
    #[inline(always)]
    pub const fn op1_tstmp_e2(self) -> OP1_TSTMP_E2 {
        unsafe { <OP1_TSTMP_E2>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x13c - Generator2 timer stamp E1 value register"]
    #[inline(always)]
    pub const fn op2_tstmp_e1(self) -> OP2_TSTMP_E1 {
        unsafe { <OP2_TSTMP_E1>::from_ptr(self.ptr.wrapping_add(316).cast()) }
    }
    #[doc = "0x140 - Generator2 timer stamp E2 value register"]
    #[inline(always)]
    pub const fn op2_tstmp_e2(self) -> OP2_TSTMP_E2 {
        unsafe { <OP2_TSTMP_E2>::from_ptr(self.ptr.wrapping_add(320).cast()) }
    }
    #[doc = "0x144 - Global configuration register"]
    #[inline(always)]
    pub const fn clk(self) -> CLK {
        unsafe { <CLK>::from_ptr(self.ptr.wrapping_add(324).cast()) }
    }
    #[doc = "0x148 - Version register."]
    #[inline(always)]
    pub const fn version(self) -> VERSION {
        unsafe { <VERSION>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
}
#[doc = "PWM clock prescaler register.\n\nRead-write, reset value `0`. Fields: [`R`](clk_cfg::R), [`W`](clk_cfg::W)."]
pub type CLK_CFG = crate::Reg<clk_cfg::CLK_CFG_SPEC>;
#[doc = "PWM clock prescaler register."]
pub mod clk_cfg;
#[doc = "Cluster TIMER%s, containing TIMER?_CFG0, TIMER?_CFG1, TIMER?_SYNC, TIMER?_STATUS"]
pub use self::timer::TIMER;
#[doc = r"Cluster"]
#[doc = "Cluster TIMER%s, containing TIMER?_CFG0, TIMER?_CFG1, TIMER?_SYNC, TIMER?_STATUS"]
pub mod timer;
#[doc = "Synchronization input selection register for PWM timers.\n\nRead-write, reset value `0`. Fields: [`R`](timer_synci_cfg::R), [`W`](timer_synci_cfg::W)."]
pub type TIMER_SYNCI_CFG = crate::Reg<timer_synci_cfg::TIMER_SYNCI_CFG_SPEC>;
#[doc = "Synchronization input selection register for PWM timers."]
pub mod timer_synci_cfg;
#[doc = "PWM operator's timer select register\n\nRead-write, reset value `0`. Fields: [`R`](operator_timersel::R), [`W`](operator_timersel::W)."]
pub type OPERATOR_TIMERSEL = crate::Reg<operator_timersel::OPERATOR_TIMERSEL_SPEC>;
#[doc = "PWM operator's timer select register"]
pub mod operator_timersel;
#[doc = "Cluster CH%s, containing GEN?_STMP_CFG, GEN?_TSTMP_A, GEN?_TSTMP_B, GEN?_CFG0, GEN?_FORCE, GEN?_A, GEN?_B, DT?_CFG, DT?_FED_CFG, DT?_RED_CFG, CARRIER?_CFG, FH?_CFG0, FH?_CFG1, FH?_STATUS"]
pub use self::ch::CH;
#[doc = r"Cluster"]
#[doc = "Cluster CH%s, containing GEN?_STMP_CFG, GEN?_TSTMP_A, GEN?_TSTMP_B, GEN?_CFG0, GEN?_FORCE, GEN?_A, GEN?_B, DT?_CFG, DT?_FED_CFG, DT?_RED_CFG, CARRIER?_CFG, FH?_CFG0, FH?_CFG1, FH?_STATUS"]
pub mod ch;
#[doc = "Fault detection configuration and status register\n\nRead-write, reset value `0`. Fields: [`R`](fault_detect::R), [`W`](fault_detect::W)."]
pub type FAULT_DETECT = crate::Reg<fault_detect::FAULT_DETECT_SPEC>;
#[doc = "Fault detection configuration and status register"]
pub mod fault_detect;
#[doc = "Capture timer configuration register\n\nRead-write, reset value `0`. Fields: [`R`](cap_timer_cfg::R), [`W`](cap_timer_cfg::W)."]
pub type CAP_TIMER_CFG = crate::Reg<cap_timer_cfg::CAP_TIMER_CFG_SPEC>;
#[doc = "Capture timer configuration register"]
pub mod cap_timer_cfg;
#[doc = "Capture timer sync phase register\n\nRead-write, reset value `0`. Fields: [`R`](cap_timer_phase::R), [`W`](cap_timer_phase::W)."]
pub type CAP_TIMER_PHASE = crate::Reg<cap_timer_phase::CAP_TIMER_PHASE_SPEC>;
#[doc = "Capture timer sync phase register"]
pub mod cap_timer_phase;
#[doc = "Capture channel %s configuration and enable\n\nRead-write, reset value `0`. Fields: [`R`](cap_ch_cfg::R), [`W`](cap_ch_cfg::W)."]
pub type CAP_CH_CFG = crate::Reg<cap_ch_cfg::CAP_CH_CFG_SPEC>;
#[doc = "Capture channel %s configuration and enable"]
pub mod cap_ch_cfg;
#[doc = "Value of last capture on channel %s\n\nRead-only, reset value `0`. Fields: [`R`](cap_ch::R)."]
pub type CAP_CH = crate::Reg<cap_ch::CAP_CH_SPEC>;
#[doc = "Value of last capture on channel %s"]
pub mod cap_ch;
#[doc = "Last capture trigger edge information register\n\nRead-only, reset value `0`. Fields: [`R`](cap_status::R)."]
pub type CAP_STATUS = crate::Reg<cap_status::CAP_STATUS_SPEC>;
#[doc = "Last capture trigger edge information register"]
pub mod cap_status;
#[doc = "Generator Update configuration register\n\nRead-write, reset value `0x05`. Fields: [`R`](update_cfg::R), [`W`](update_cfg::W)."]
pub type UPDATE_CFG = crate::Reg<update_cfg::UPDATE_CFG_SPEC>;
#[doc = "Generator Update configuration register"]
pub mod update_cfg;
#[doc = "Interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "Interrupt enable register"]
pub mod int_ena;
#[doc = "Interrupt raw status register\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "Interrupt raw status register"]
pub mod int_raw;
#[doc = "Interrupt masked status register\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "Interrupt masked status register"]
pub mod int_st;
#[doc = "Interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "Interrupt clear register"]
pub mod int_clr;
#[doc = "Event enable register\n\nRead-write, reset value `0`. Fields: [`R`](evt_en::R), [`W`](evt_en::W)."]
pub type EVT_EN = crate::Reg<evt_en::EVT_EN_SPEC>;
#[doc = "Event enable register"]
pub mod evt_en;
#[doc = "Task enable register\n\nRead-write, reset value `0`. Fields: [`R`](task_en::R), [`W`](task_en::W)."]
pub type TASK_EN = crate::Reg<task_en::TASK_EN_SPEC>;
#[doc = "Task enable register"]
pub mod task_en;
#[doc = "Event enable register2\n\nRead-write, reset value `0`. Fields: [`R`](evt_en2::R), [`W`](evt_en2::W)."]
pub type EVT_EN2 = crate::Reg<evt_en2::EVT_EN2_SPEC>;
#[doc = "Event enable register2"]
pub mod evt_en2;
#[doc = "Generator0 timer stamp E1 value register\n\nRead-write, reset value `0`. Fields: [`R`](op0_tstmp_e1::R), [`W`](op0_tstmp_e1::W)."]
pub type OP0_TSTMP_E1 = crate::Reg<op0_tstmp_e1::OP0_TSTMP_E1_SPEC>;
#[doc = "Generator0 timer stamp E1 value register"]
pub mod op0_tstmp_e1;
#[doc = "Generator1 timer stamp E1 value register\n\nRead-write, reset value `0`. Fields: [`R`](op1_tstmp_e1::R), [`W`](op1_tstmp_e1::W)."]
pub type OP1_TSTMP_E1 = crate::Reg<op1_tstmp_e1::OP1_TSTMP_E1_SPEC>;
#[doc = "Generator1 timer stamp E1 value register"]
pub mod op1_tstmp_e1;
#[doc = "Generator2 timer stamp E1 value register\n\nRead-write, reset value `0`. Fields: [`R`](op2_tstmp_e1::R), [`W`](op2_tstmp_e1::W)."]
pub type OP2_TSTMP_E1 = crate::Reg<op2_tstmp_e1::OP2_TSTMP_E1_SPEC>;
#[doc = "Generator2 timer stamp E1 value register"]
pub mod op2_tstmp_e1;
#[doc = "Generator0 timer stamp E2 value register\n\nRead-write, reset value `0`. Fields: [`R`](op0_tstmp_e2::R), [`W`](op0_tstmp_e2::W)."]
pub type OP0_TSTMP_E2 = crate::Reg<op0_tstmp_e2::OP0_TSTMP_E2_SPEC>;
#[doc = "Generator0 timer stamp E2 value register"]
pub mod op0_tstmp_e2;
#[doc = "Generator1 timer stamp E2 value register\n\nRead-write, reset value `0`. Fields: [`R`](op1_tstmp_e2::R), [`W`](op1_tstmp_e2::W)."]
pub type OP1_TSTMP_E2 = crate::Reg<op1_tstmp_e2::OP1_TSTMP_E2_SPEC>;
#[doc = "Generator1 timer stamp E2 value register"]
pub mod op1_tstmp_e2;
#[doc = "Generator2 timer stamp E2 value register\n\nRead-write, reset value `0`. Fields: [`R`](op2_tstmp_e2::R), [`W`](op2_tstmp_e2::W)."]
pub type OP2_TSTMP_E2 = crate::Reg<op2_tstmp_e2::OP2_TSTMP_E2_SPEC>;
#[doc = "Generator2 timer stamp E2 value register"]
pub mod op2_tstmp_e2;
#[doc = "Global configuration register\n\nRead-write, reset value `0`. Fields: [`R`](clk::R), [`W`](clk::W)."]
pub type CLK = crate::Reg<clk::CLK_SPEC>;
#[doc = "Global configuration register"]
pub mod clk;
pub use crate::aes::{date as version, DATE as VERSION};
