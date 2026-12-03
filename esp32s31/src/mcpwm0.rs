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
    #[doc = "0x00..0x0c - PWM timer%s period and update method configuration register."]
    #[inline(always)]
    pub const fn timer_cfg0(self, n: usize) -> TIMER_CFG0 {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <TIMER_CFG0>::from_ptr(self.ptr.wrapping_add(0 + n * 16).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x0c - PWM timer%s period and update method configuration register."]
    #[inline(always)]
    pub fn timer_cfg0_iter(self) -> crate::ArrayIter<TIMER_CFG0> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 16, 3) }
    }
    #[doc = "0x04..0x10 - PWM timer%s working mode and start/stop control register."]
    #[inline(always)]
    pub const fn timer_cfg1(self, n: usize) -> TIMER_CFG1 {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <TIMER_CFG1>::from_ptr(self.ptr.wrapping_add(4 + n * 16).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x04..0x10 - PWM timer%s working mode and start/stop control register."]
    #[inline(always)]
    pub fn timer_cfg1_iter(self) -> crate::ArrayIter<TIMER_CFG1> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4), 16, 3) }
    }
    #[doc = "0x08..0x14 - PWM timer%s sync function configuration register."]
    #[inline(always)]
    pub const fn timer_sync(self, n: usize) -> TIMER_SYNC {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <TIMER_SYNC>::from_ptr(self.ptr.wrapping_add(8 + n * 16).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x08..0x14 - PWM timer%s sync function configuration register."]
    #[inline(always)]
    pub fn timer_sync_iter(self) -> crate::ArrayIter<TIMER_SYNC> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(8), 16, 3) }
    }
    #[doc = "0x0c..0x18 - PWM timer%s status register."]
    #[inline(always)]
    pub const fn timer_status(self, n: usize) -> TIMER_STATUS {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <TIMER_STATUS>::from_ptr(self.ptr.wrapping_add(12 + n * 16).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x0c..0x18 - PWM timer%s status register."]
    #[inline(always)]
    pub fn timer_status_iter(self) -> crate::ArrayIter<TIMER_STATUS> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(12), 16, 3) }
    }
    #[doc = "0x30 - Synchronization input selection register for PWM timers."]
    #[inline(always)]
    pub const fn timer_synci_cfg(self) -> TIMER_SYNCI_CFG {
        unsafe { <TIMER_SYNCI_CFG>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - PWM operator's timer select register"]
    #[inline(always)]
    pub const fn operator_timersel(self) -> OPERATOR_TIMERSEL {
        unsafe { <OPERATOR_TIMERSEL>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38..0x44 - Generator%s time stamp registers A and B transfer status and update method register"]
    #[inline(always)]
    pub const fn gen_stmp_cfg(self, n: usize) -> GEN_STMP_CFG {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <GEN_STMP_CFG>::from_ptr(self.ptr.wrapping_add(56 + n * 56).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x38..0x44 - Generator%s time stamp registers A and B transfer status and update method register"]
    #[inline(always)]
    pub fn gen_stmp_cfg_iter(self) -> crate::ArrayIter<GEN_STMP_CFG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(56), 56, 3) }
    }
    #[doc = "0x3c..0x48 - Generator%s time stamp A's shadow register"]
    #[inline(always)]
    pub const fn gen_tstmp_a(self, n: usize) -> GEN_TSTMP_A {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <GEN_TSTMP_A>::from_ptr(self.ptr.wrapping_add(60 + n * 56).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x3c..0x48 - Generator%s time stamp A's shadow register"]
    #[inline(always)]
    pub fn gen_tstmp_a_iter(self) -> crate::ArrayIter<GEN_TSTMP_A> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(60), 56, 3) }
    }
    #[doc = "0x40..0x4c - Generator%s time stamp B's shadow register"]
    #[inline(always)]
    pub const fn gen_tstmp_b(self, n: usize) -> GEN_TSTMP_B {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <GEN_TSTMP_B>::from_ptr(self.ptr.wrapping_add(64 + n * 56).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x40..0x4c - Generator%s time stamp B's shadow register"]
    #[inline(always)]
    pub fn gen_tstmp_b_iter(self) -> crate::ArrayIter<GEN_TSTMP_B> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(64), 56, 3) }
    }
    #[doc = "0x44..0x50 - Generator%s fault event T0 and T1 configuration register"]
    #[inline(always)]
    pub const fn gen_cfg0(self, n: usize) -> GEN_CFG0 {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <GEN_CFG0>::from_ptr(self.ptr.wrapping_add(68 + n * 56).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x44..0x50 - Generator%s fault event T0 and T1 configuration register"]
    #[inline(always)]
    pub fn gen_cfg0_iter(self) -> crate::ArrayIter<GEN_CFG0> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(68), 56, 3) }
    }
    #[doc = "0x48..0x54 - Generator%s output signal force mode register."]
    #[inline(always)]
    pub const fn gen_force(self, n: usize) -> GEN_FORCE {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <GEN_FORCE>::from_ptr(self.ptr.wrapping_add(72 + n * 56).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x48..0x54 - Generator%s output signal force mode register."]
    #[inline(always)]
    pub fn gen_force_iter(self) -> crate::ArrayIter<GEN_FORCE> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(72), 56, 3) }
    }
    #[doc = "0x4c..0x58 - PWM%s output signal A actions configuration register"]
    #[inline(always)]
    pub const fn gen_a(self, n: usize) -> GEN_A {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <GEN_A>::from_ptr(self.ptr.wrapping_add(76 + n * 56).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x4c..0x58 - PWM%s output signal A actions configuration register"]
    #[inline(always)]
    pub fn gen_a_iter(self) -> crate::ArrayIter<GEN_A> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(76), 56, 3) }
    }
    #[doc = "0x50..0x5c - PWM%s output signal B actions configuration register"]
    #[inline(always)]
    pub const fn gen_b(self, n: usize) -> GEN_B {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <GEN_B>::from_ptr(self.ptr.wrapping_add(80 + n * 56).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x50..0x5c - PWM%s output signal B actions configuration register"]
    #[inline(always)]
    pub fn gen_b_iter(self) -> crate::ArrayIter<GEN_B> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(80), 56, 3) }
    }
    #[doc = "0x54..0x60 - Dead time configuration register"]
    #[inline(always)]
    pub const fn dt_cfg(self, n: usize) -> DT_CFG {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <DT_CFG>::from_ptr(self.ptr.wrapping_add(84 + n * 56).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x54..0x60 - Dead time configuration register"]
    #[inline(always)]
    pub fn dt_cfg_iter(self) -> crate::ArrayIter<DT_CFG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(84), 56, 3) }
    }
    #[doc = "0x58..0x64 - Falling edge delay (FED) shadow register"]
    #[inline(always)]
    pub const fn dt_fed_cfg(self, n: usize) -> DT_FED_CFG {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <DT_FED_CFG>::from_ptr(self.ptr.wrapping_add(88 + n * 56).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x58..0x64 - Falling edge delay (FED) shadow register"]
    #[inline(always)]
    pub fn dt_fed_cfg_iter(self) -> crate::ArrayIter<DT_FED_CFG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(88), 56, 3) }
    }
    #[doc = "0x5c..0x68 - Rising edge delay (RED) shadow register"]
    #[inline(always)]
    pub const fn dt_red_cfg(self, n: usize) -> DT_RED_CFG {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <DT_RED_CFG>::from_ptr(self.ptr.wrapping_add(92 + n * 56).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x5c..0x68 - Rising edge delay (RED) shadow register"]
    #[inline(always)]
    pub fn dt_red_cfg_iter(self) -> crate::ArrayIter<DT_RED_CFG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(92), 56, 3) }
    }
    #[doc = "0x60..0x6c - Carrier%s configuration register"]
    #[inline(always)]
    pub const fn carrier_cfg(self, n: usize) -> CARRIER_CFG {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <CARRIER_CFG>::from_ptr(self.ptr.wrapping_add(96 + n * 56).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x60..0x6c - Carrier%s configuration register"]
    #[inline(always)]
    pub fn carrier_cfg_iter(self) -> crate::ArrayIter<CARRIER_CFG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(96), 56, 3) }
    }
    #[doc = "0x64..0x70 - PWM%s A and PWM%s B trip events actions configuration register"]
    #[inline(always)]
    pub const fn fh_cfg0(self, n: usize) -> FH_CFG0 {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <FH_CFG0>::from_ptr(self.ptr.wrapping_add(100 + n * 56).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x64..0x70 - PWM%s A and PWM%s B trip events actions configuration register"]
    #[inline(always)]
    pub fn fh_cfg0_iter(self) -> crate::ArrayIter<FH_CFG0> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(100), 56, 3) }
    }
    #[doc = "0x68..0x74 - Software triggers for fault handler actions configuration register"]
    #[inline(always)]
    pub const fn fh_cfg1(self, n: usize) -> FH_CFG1 {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <FH_CFG1>::from_ptr(self.ptr.wrapping_add(104 + n * 56).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x68..0x74 - Software triggers for fault handler actions configuration register"]
    #[inline(always)]
    pub fn fh_cfg1_iter(self) -> crate::ArrayIter<FH_CFG1> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(104), 56, 3) }
    }
    #[doc = "0x6c..0x78 - Fault events status register"]
    #[inline(always)]
    pub const fn fh_status(self, n: usize) -> FH_STATUS {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <FH_STATUS>::from_ptr(self.ptr.wrapping_add(108 + n * 56).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x6c..0x78 - Fault events status register"]
    #[inline(always)]
    pub fn fh_status_iter(self) -> crate::ArrayIter<FH_STATUS> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(108), 56, 3) }
    }
    #[doc = "0xe0 - Fault detection configuration and status register"]
    #[inline(always)]
    pub const fn fault_detect(self) -> FAULT_DETECT {
        unsafe { <FAULT_DETECT>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - Capture timer configuration register"]
    #[inline(always)]
    pub const fn cap_timer_cfg(self) -> CAP_TIMER_CFG {
        unsafe { <CAP_TIMER_CFG>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - Capture timer sync phase register"]
    #[inline(always)]
    pub const fn cap_timer_phase(self) -> CAP_TIMER_PHASE {
        unsafe { <CAP_TIMER_PHASE>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec..0xf8 - Capture channel %s configuration register"]
    #[inline(always)]
    pub const fn cap_ch_cfg(self, n: usize) -> CAP_CH_CFG {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <CAP_CH_CFG>::from_ptr(self.ptr.wrapping_add(236 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xec..0xf8 - Capture channel %s configuration register"]
    #[inline(always)]
    pub fn cap_ch_cfg_iter(self) -> crate::ArrayIter<CAP_CH_CFG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(236), 4, 3) }
    }
    #[doc = "0xf8..0x104 - CAP%s capture value register"]
    #[inline(always)]
    pub const fn cap_ch(self, n: usize) -> CAP_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <CAP_CH>::from_ptr(self.ptr.wrapping_add(248 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xf8..0x104 - CAP%s capture value register"]
    #[inline(always)]
    pub fn cap_ch_iter(self) -> crate::ArrayIter<CAP_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(248), 4, 3) }
    }
    #[doc = "0x104 - Last capture trigger edge information register"]
    #[inline(always)]
    pub const fn cap_status(self) -> CAP_STATUS {
        unsafe { <CAP_STATUS>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - Generator Update configuration register"]
    #[inline(always)]
    pub const fn update_cfg(self) -> UPDATE_CFG {
        unsafe { <UPDATE_CFG>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - Interrupt enable register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - Interrupt raw status register"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - Interrupt masked status register"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - Interrupt clear register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - Event enable register"]
    #[inline(always)]
    pub const fn evt_en(self) -> EVT_EN {
        unsafe { <EVT_EN>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - Task enable register"]
    #[inline(always)]
    pub const fn task_en(self) -> TASK_EN {
        unsafe { <TASK_EN>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x124 - Event enable register2"]
    #[inline(always)]
    pub const fn evt_en2(self) -> EVT_EN2 {
        unsafe { <EVT_EN2>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x128..0x134 - Generator%s timer stamp E1 value register"]
    #[inline(always)]
    pub const fn op_tstmp_e1(self, n: usize) -> OP_TSTMP_E1 {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <OP_TSTMP_E1>::from_ptr(self.ptr.wrapping_add(296 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x128..0x134 - Generator%s timer stamp E1 value register"]
    #[inline(always)]
    pub fn op_tstmp_e1_iter(self) -> crate::ArrayIter<OP_TSTMP_E1> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(296), 8, 3) }
    }
    #[doc = "0x12c..0x138 - Generator%s timer stamp E2 value register"]
    #[inline(always)]
    pub const fn op_tstmp_e2(self, n: usize) -> OP_TSTMP_E2 {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <OP_TSTMP_E2>::from_ptr(self.ptr.wrapping_add(300 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x12c..0x138 - Generator%s timer stamp E2 value register"]
    #[inline(always)]
    pub fn op_tstmp_e2_iter(self) -> crate::ArrayIter<OP_TSTMP_E2> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(300), 8, 3) }
    }
    #[doc = "0x140 - Global configuration register"]
    #[inline(always)]
    pub const fn clk(self) -> CLK {
        unsafe { <CLK>::from_ptr(self.ptr.wrapping_add(320).cast()) }
    }
    #[doc = "0x144 - Version register."]
    #[inline(always)]
    pub const fn version(self) -> VERSION {
        unsafe { <VERSION>::from_ptr(self.ptr.wrapping_add(324).cast()) }
    }
    #[doc = "0x14c..0x158 - PWM timer%s timestamp a configuration register."]
    #[inline(always)]
    pub const fn timer_cfg2(self, n: usize) -> TIMER_CFG2 {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <TIMER_CFG2>::from_ptr(self.ptr.wrapping_add(332 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x14c..0x158 - PWM timer%s timestamp a configuration register."]
    #[inline(always)]
    pub fn timer_cfg2_iter(self) -> crate::ArrayIter<TIMER_CFG2> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(332), 8, 3) }
    }
    #[doc = "0x150..0x15c - PWM timer%s timestamp b configuration register."]
    #[inline(always)]
    pub const fn timer_cfg3(self, n: usize) -> TIMER_CFG3 {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <TIMER_CFG3>::from_ptr(self.ptr.wrapping_add(336 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x150..0x15c - PWM timer%s timestamp b configuration register."]
    #[inline(always)]
    pub fn timer_cfg3_iter(self) -> crate::ArrayIter<TIMER_CFG3> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(336), 8, 3) }
    }
}
#[doc = "PWM timer%s period and update method configuration register.\n\nRead-write, reset value `0xff00`. Fields: [`R`](timer_cfg0::R), [`W`](timer_cfg0::W)."]
pub type TIMER_CFG0 = crate::Reg<timer_cfg0::TIMER_CFG0_SPEC>;
#[doc = "PWM timer%s period and update method configuration register."]
pub mod timer_cfg0;
#[doc = "PWM timer%s working mode and start/stop control register.\n\nRead-write, reset value `0`. Fields: [`R`](timer_cfg1::R), [`W`](timer_cfg1::W)."]
pub type TIMER_CFG1 = crate::Reg<timer_cfg1::TIMER_CFG1_SPEC>;
#[doc = "PWM timer%s working mode and start/stop control register."]
pub mod timer_cfg1;
#[doc = "PWM timer%s sync function configuration register.\n\nRead-write, reset value `0`. Fields: [`R`](timer_sync::R), [`W`](timer_sync::W)."]
pub type TIMER_SYNC = crate::Reg<timer_sync::TIMER_SYNC_SPEC>;
#[doc = "PWM timer%s sync function configuration register."]
pub mod timer_sync;
#[doc = "PWM timer%s status register.\n\nRead-only, reset value `0`. Fields: [`R`](timer_status::R)."]
pub type TIMER_STATUS = crate::Reg<timer_status::TIMER_STATUS_SPEC>;
#[doc = "PWM timer%s status register."]
pub mod timer_status;
#[doc = "Synchronization input selection register for PWM timers.\n\nRead-write, reset value `0`. Fields: [`R`](timer_synci_cfg::R), [`W`](timer_synci_cfg::W)."]
pub type TIMER_SYNCI_CFG = crate::Reg<timer_synci_cfg::TIMER_SYNCI_CFG_SPEC>;
#[doc = "Synchronization input selection register for PWM timers."]
pub mod timer_synci_cfg;
#[doc = "PWM operator's timer select register\n\nRead-write, reset value `0`. Fields: [`R`](operator_timersel::R), [`W`](operator_timersel::W)."]
pub type OPERATOR_TIMERSEL = crate::Reg<operator_timersel::OPERATOR_TIMERSEL_SPEC>;
#[doc = "PWM operator's timer select register"]
pub mod operator_timersel;
#[doc = "Generator%s time stamp registers A and B transfer status and update method register\n\nRead-write, reset value `0`. Fields: [`R`](gen_stmp_cfg::R), [`W`](gen_stmp_cfg::W)."]
pub type GEN_STMP_CFG = crate::Reg<gen_stmp_cfg::GEN_STMP_CFG_SPEC>;
#[doc = "Generator%s time stamp registers A and B transfer status and update method register"]
pub mod gen_stmp_cfg;
#[doc = "Generator%s time stamp A's shadow register\n\nRead-write, reset value `0`. Fields: [`R`](gen_tstmp_a::R), [`W`](gen_tstmp_a::W)."]
pub type GEN_TSTMP_A = crate::Reg<gen_tstmp_a::GEN_TSTMP_A_SPEC>;
#[doc = "Generator%s time stamp A's shadow register"]
pub mod gen_tstmp_a;
#[doc = "Generator%s time stamp B's shadow register\n\nRead-write, reset value `0`. Fields: [`R`](gen_tstmp_b::R), [`W`](gen_tstmp_b::W)."]
pub type GEN_TSTMP_B = crate::Reg<gen_tstmp_b::GEN_TSTMP_B_SPEC>;
#[doc = "Generator%s time stamp B's shadow register"]
pub mod gen_tstmp_b;
#[doc = "Generator%s fault event T0 and T1 configuration register\n\nRead-write, reset value `0`. Fields: [`R`](gen_cfg0::R), [`W`](gen_cfg0::W)."]
pub type GEN_CFG0 = crate::Reg<gen_cfg0::GEN_CFG0_SPEC>;
#[doc = "Generator%s fault event T0 and T1 configuration register"]
pub mod gen_cfg0;
#[doc = "Generator%s output signal force mode register.\n\nRead-write, reset value `0x20`. Fields: [`R`](gen_force::R), [`W`](gen_force::W)."]
pub type GEN_FORCE = crate::Reg<gen_force::GEN_FORCE_SPEC>;
#[doc = "Generator%s output signal force mode register."]
pub mod gen_force;
#[doc = "PWM%s output signal A actions configuration register\n\nRead-write, reset value `0`. Fields: [`R`](gen_a::R), [`W`](gen_a::W)."]
pub type GEN_A = crate::Reg<gen_a::GEN_A_SPEC>;
#[doc = "PWM%s output signal A actions configuration register"]
pub mod gen_a;
#[doc = "PWM%s output signal B actions configuration register\n\nRead-write, reset value `0`. Fields: [`R`](gen_b::R), [`W`](gen_b::W)."]
pub type GEN_B = crate::Reg<gen_b::GEN_B_SPEC>;
#[doc = "PWM%s output signal B actions configuration register"]
pub mod gen_b;
#[doc = "Dead time configuration register\n\nRead-write, reset value `0x0001_8000`. Fields: [`R`](dt_cfg::R), [`W`](dt_cfg::W)."]
pub type DT_CFG = crate::Reg<dt_cfg::DT_CFG_SPEC>;
#[doc = "Dead time configuration register"]
pub mod dt_cfg;
#[doc = "Falling edge delay (FED) shadow register\n\nRead-write, reset value `0`. Fields: [`R`](dt_fed_cfg::R), [`W`](dt_fed_cfg::W)."]
pub type DT_FED_CFG = crate::Reg<dt_fed_cfg::DT_FED_CFG_SPEC>;
#[doc = "Falling edge delay (FED) shadow register"]
pub mod dt_fed_cfg;
#[doc = "Rising edge delay (RED) shadow register\n\nRead-write, reset value `0`. Fields: [`R`](dt_red_cfg::R), [`W`](dt_red_cfg::W)."]
pub type DT_RED_CFG = crate::Reg<dt_red_cfg::DT_RED_CFG_SPEC>;
#[doc = "Rising edge delay (RED) shadow register"]
pub mod dt_red_cfg;
#[doc = "Carrier%s configuration register\n\nRead-write, reset value `0`. Fields: [`R`](carrier_cfg::R), [`W`](carrier_cfg::W)."]
pub type CARRIER_CFG = crate::Reg<carrier_cfg::CARRIER_CFG_SPEC>;
#[doc = "Carrier%s configuration register"]
pub mod carrier_cfg;
#[doc = "PWM%s A and PWM%s B trip events actions configuration register\n\nRead-write, reset value `0`. Fields: [`R`](fh_cfg0::R), [`W`](fh_cfg0::W)."]
pub type FH_CFG0 = crate::Reg<fh_cfg0::FH_CFG0_SPEC>;
#[doc = "PWM%s A and PWM%s B trip events actions configuration register"]
pub mod fh_cfg0;
#[doc = "Software triggers for fault handler actions configuration register\n\nRead-write, reset value `0`. Fields: [`R`](fh_cfg1::R), [`W`](fh_cfg1::W)."]
pub type FH_CFG1 = crate::Reg<fh_cfg1::FH_CFG1_SPEC>;
#[doc = "Software triggers for fault handler actions configuration register"]
pub mod fh_cfg1;
#[doc = "Fault events status register\n\nRead-only, reset value `0`. Fields: [`R`](fh_status::R)."]
pub type FH_STATUS = crate::Reg<fh_status::FH_STATUS_SPEC>;
#[doc = "Fault events status register"]
pub mod fh_status;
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
#[doc = "Capture channel %s configuration register\n\nRead-write, reset value `0`. Fields: [`R`](cap_ch_cfg::R), [`W`](cap_ch_cfg::W)."]
pub type CAP_CH_CFG = crate::Reg<cap_ch_cfg::CAP_CH_CFG_SPEC>;
#[doc = "Capture channel %s configuration register"]
pub mod cap_ch_cfg;
#[doc = "CAP%s capture value register\n\nRead-only, reset value `0`. Fields: [`R`](cap_ch::R)."]
pub type CAP_CH = crate::Reg<cap_ch::CAP_CH_SPEC>;
#[doc = "CAP%s capture value register"]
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
#[doc = "Generator%s timer stamp E1 value register\n\nRead-write, reset value `0`. Fields: [`R`](op_tstmp_e1::R), [`W`](op_tstmp_e1::W)."]
pub type OP_TSTMP_E1 = crate::Reg<op_tstmp_e1::OP_TSTMP_E1_SPEC>;
#[doc = "Generator%s timer stamp E1 value register"]
pub mod op_tstmp_e1;
#[doc = "Generator%s timer stamp E2 value register\n\nRead-write, reset value `0`. Fields: [`R`](op_tstmp_e2::R), [`W`](op_tstmp_e2::W)."]
pub type OP_TSTMP_E2 = crate::Reg<op_tstmp_e2::OP_TSTMP_E2_SPEC>;
#[doc = "Generator%s timer stamp E2 value register"]
pub mod op_tstmp_e2;
#[doc = "Global configuration register\n\nRead-write, reset value `0`. Fields: [`R`](clk::R), [`W`](clk::W)."]
pub type CLK = crate::Reg<clk::CLK_SPEC>;
#[doc = "Global configuration register"]
pub mod clk;
#[doc = "Version register.\n\nRead-write, reset value `0x0240_3190`. Fields: [`R`](version::R), [`W`](version::W)."]
pub type VERSION = crate::Reg<version::VERSION_SPEC>;
#[doc = "Version register."]
pub mod version;
#[doc = "PWM timer%s timestamp a configuration register.\n\nRead-write, reset value `0xff`. Fields: [`R`](timer_cfg2::R), [`W`](timer_cfg2::W)."]
pub type TIMER_CFG2 = crate::Reg<timer_cfg2::TIMER_CFG2_SPEC>;
#[doc = "PWM timer%s timestamp a configuration register."]
pub mod timer_cfg2;
#[doc = "PWM timer%s timestamp b configuration register.\n\nRead-write, reset value `0xff`. Fields: [`R`](timer_cfg3::R), [`W`](timer_cfg3::W)."]
pub type TIMER_CFG3 = crate::Reg<timer_cfg3::TIMER_CFG3_SPEC>;
#[doc = "PWM timer%s timestamp b configuration register."]
pub mod timer_cfg3;
