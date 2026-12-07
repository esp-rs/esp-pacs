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
    #[doc = "0x00 - Sets the power options of crystal and PLL clocks, and initiates reset by software"]
    #[inline(always)]
    pub const fn options0(self) -> OPTIONS0 {
        unsafe { <OPTIONS0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - RTC timer threshold register 0"]
    #[inline(always)]
    pub const fn slp_timer0(self) -> SLP_TIMER0 {
        unsafe { <SLP_TIMER0>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - RTC timer threshold register 1"]
    #[inline(always)]
    pub const fn slp_timer1(self) -> SLP_TIMER1 {
        unsafe { <SLP_TIMER1>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - RTC timer update control register"]
    #[inline(always)]
    pub const fn time_update(self) -> TIME_UPDATE {
        unsafe { <TIME_UPDATE>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Stores the lower 32 bits of RTC timer 0."]
    #[inline(always)]
    pub const fn time_low0(self) -> TIME_LOW0 {
        unsafe { <TIME_LOW0>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Stores the higher 16 bits of RTC timer 0"]
    #[inline(always)]
    pub const fn time_high0(self) -> TIME_HIGH0 {
        unsafe { <TIME_HIGH0>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Configures the sleep / reject / wakeup state"]
    #[inline(always)]
    pub const fn state0(self) -> STATE0 {
        unsafe { <STATE0>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Configures CPU stall options"]
    #[inline(always)]
    pub const fn timer1(self) -> TIMER1 {
        unsafe { <TIMER1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Configures RTC slow clock and touch controller"]
    #[inline(always)]
    pub const fn timer2(self) -> TIMER2 {
        unsafe { <TIMER2>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - configure some wait time for power on"]
    #[inline(always)]
    pub const fn timer3(self) -> TIMER3 {
        unsafe { <TIMER3>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - configure some wait time for power on"]
    #[inline(always)]
    pub const fn timer4(self) -> TIMER4 {
        unsafe { <TIMER4>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Configures the minimal sleep cycles"]
    #[inline(always)]
    pub const fn timer5(self) -> TIMER5 {
        unsafe { <TIMER5>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Configure minimal sleep cycles register"]
    #[inline(always)]
    pub const fn timer6(self) -> TIMER6 {
        unsafe { <TIMER6>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Configures the power options for I2C and PLLA"]
    #[inline(always)]
    pub const fn ana_conf(self) -> ANA_CONF {
        unsafe { <ANA_CONF>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - Indicates the CPU reset source. For more information about the reset cause, please refer to Table \\ref{table:resetreasons} in Chapter \\ref{module:ResetandClock} \\textit{\nameref{module:ResetandClock}}."]
    #[inline(always)]
    pub const fn reset_state(self) -> RESET_STATE {
        unsafe { <RESET_STATE>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - Wakeup bitmap enabling register"]
    #[inline(always)]
    pub const fn wakeup_state(self) -> WAKEUP_STATE {
        unsafe { <WAKEUP_STATE>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - RTC interrupt enabling register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - RTC interrupt raw register"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - RTC interrupt state register"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - RTC interrupt clear register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - Reservation register 0"]
    #[inline(always)]
    pub const fn store0(self) -> STORE0 {
        unsafe { <STORE0>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - Reservation register 1"]
    #[inline(always)]
    pub const fn store1(self) -> STORE1 {
        unsafe { <STORE1>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - Reservation register 2"]
    #[inline(always)]
    pub const fn store2(self) -> STORE2 {
        unsafe { <STORE2>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - Reservation register 3"]
    #[inline(always)]
    pub const fn store3(self) -> STORE3 {
        unsafe { <STORE3>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - 32 kHz crystal oscillator configuration register"]
    #[inline(always)]
    pub const fn ext_xtl_conf(self) -> EXT_XTL_CONF {
        unsafe { <EXT_XTL_CONF>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - GPIO wakeup configuration register"]
    #[inline(always)]
    pub const fn ext_wakeup_conf(self) -> EXT_WAKEUP_CONF {
        unsafe { <EXT_WAKEUP_CONF>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - Configures sleep / reject options"]
    #[inline(always)]
    pub const fn slp_reject_conf(self) -> SLP_REJECT_CONF {
        unsafe { <SLP_REJECT_CONF>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - CPU sel option"]
    #[inline(always)]
    pub const fn cpu_period_conf(self) -> CPU_PERIOD_CONF {
        unsafe { <CPU_PERIOD_CONF>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - configure sdio active register"]
    #[inline(always)]
    pub const fn sdio_act_conf(self) -> SDIO_ACT_CONF {
        unsafe { <SDIO_ACT_CONF>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - RTC clock configuration register"]
    #[inline(always)]
    pub const fn clk_conf(self) -> CLK_CONF {
        unsafe { <CLK_CONF>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - RTC slow clock configuration register"]
    #[inline(always)]
    pub const fn slow_clk_conf(self) -> SLOW_CLK_CONF {
        unsafe { <SLOW_CLK_CONF>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - configure vddsdio register"]
    #[inline(always)]
    pub const fn sdio_conf(self) -> SDIO_CONF {
        unsafe { <SDIO_CONF>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - configure power register"]
    #[inline(always)]
    pub const fn bias_conf(self) -> BIAS_CONF {
        unsafe { <BIAS_CONF>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - RTC/DIG regulator configuration register"]
    #[inline(always)]
    pub const fn reg(self) -> REG {
        unsafe { <REG>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - RTC power configuraiton register"]
    #[inline(always)]
    pub const fn pwc(self) -> PWC {
        unsafe { <PWC>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - Digital system power configuraiton register"]
    #[inline(always)]
    pub const fn dig_pwc(self) -> DIG_PWC {
        unsafe { <DIG_PWC>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - Digital system ISO configuration register"]
    #[inline(always)]
    pub const fn dig_iso(self) -> DIG_ISO {
        unsafe { <DIG_ISO>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - RTC watchdog configuration register"]
    #[inline(always)]
    pub const fn wdtconfig0(self) -> WDTCONFIG0 {
        unsafe { <WDTCONFIG0>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98..0xa8 - Configures the hold time of RTC watchdog at level %s"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `WDTCONFIG1` register.</div>"]
    #[inline(always)]
    pub const fn wdtconfig(self, n: usize) -> WDTCONFIG {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <WDTCONFIG>::from_ptr(self.ptr.wrapping_add(152 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x98..0xa8 - Configures the hold time of RTC watchdog at level %s"]
    #[inline(always)]
    pub fn wdtconfig_iter(self) -> crate::ArrayIter<WDTCONFIG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(152), 4, 4) }
    }
    #[doc = "0xa8 - RTC watchdog SW feed configuration register"]
    #[inline(always)]
    pub const fn wdtfeed(self) -> WDTFEED {
        unsafe { <WDTFEED>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - RTC watchdog write protection configuration register"]
    #[inline(always)]
    pub const fn wdtwprotect(self) -> WDTWPROTECT {
        unsafe { <WDTWPROTECT>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - Super watchdog configuration register"]
    #[inline(always)]
    pub const fn swd_conf(self) -> SWD_CONF {
        unsafe { <SWD_CONF>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - Super watchdog write protection configuration register"]
    #[inline(always)]
    pub const fn swd_wprotect(self) -> SWD_WPROTECT {
        unsafe { <SWD_WPROTECT>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - CPU stall configuration register"]
    #[inline(always)]
    pub const fn sw_cpu_stall(self) -> SW_CPU_STALL {
        unsafe { <SW_CPU_STALL>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - Reservation register 4"]
    #[inline(always)]
    pub const fn store4(self) -> STORE4 {
        unsafe { <STORE4>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - Reservation register 5"]
    #[inline(always)]
    pub const fn store5(self) -> STORE5 {
        unsafe { <STORE5>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - Reservation register 6"]
    #[inline(always)]
    pub const fn store6(self) -> STORE6 {
        unsafe { <STORE6>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - Reservation register 7"]
    #[inline(always)]
    pub const fn store7(self) -> STORE7 {
        unsafe { <STORE7>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - RTC main state machine status register"]
    #[inline(always)]
    pub const fn low_power_st(self) -> LOW_POWER_ST {
        unsafe { <LOW_POWER_ST>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - debug register"]
    #[inline(always)]
    pub const fn diag0(self) -> DIAG0 {
        unsafe { <DIAG0>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - Configures the hold options for RTC GPIOs"]
    #[inline(always)]
    pub const fn pad_hold(self) -> PAD_HOLD {
        unsafe { <PAD_HOLD>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - Configures the hold option for digital GPIOs"]
    #[inline(always)]
    pub const fn dig_pad_hold(self) -> DIG_PAD_HOLD {
        unsafe { <DIG_PAD_HOLD>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - EXT1 wakeup configuration register"]
    #[inline(always)]
    pub const fn ext_wakeup1(self) -> EXT_WAKEUP1 {
        unsafe { <EXT_WAKEUP1>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - EXT1 wakeup source register"]
    #[inline(always)]
    pub const fn ext_wakeup1_status(self) -> EXT_WAKEUP1_STATUS {
        unsafe { <EXT_WAKEUP1_STATUS>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - Brownout configuration register"]
    #[inline(always)]
    pub const fn brown_out(self) -> BROWN_OUT {
        unsafe { <BROWN_OUT>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - Stores the lower 32 bits of RTC timer 1"]
    #[inline(always)]
    pub const fn time_low1(self) -> TIME_LOW1 {
        unsafe { <TIME_LOW1>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - Stores the higher 16 bits of RTC timer 1"]
    #[inline(always)]
    pub const fn time_high1(self) -> TIME_HIGH1 {
        unsafe { <TIME_HIGH1>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - Configures the divider factor for the backup clock of 32 kHz crystal oscillator"]
    #[inline(always)]
    pub const fn xtal32k_clk_factor(self) -> XTAL32K_CLK_FACTOR {
        unsafe { <XTAL32K_CLK_FACTOR>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - 32 kHz crystal oscillator configuration register"]
    #[inline(always)]
    pub const fn xtal32k_conf(self) -> XTAL32K_CONF {
        unsafe { <XTAL32K_CONF>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - Configure coprocessor timer"]
    #[inline(always)]
    pub const fn ulp_cp_timer(self) -> ULP_CP_TIMER {
        unsafe { <ULP_CP_TIMER>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - ULP-FSM configuration register"]
    #[inline(always)]
    pub const fn ulp_cp_ctrl(self) -> ULP_CP_CTRL {
        unsafe { <ULP_CP_CTRL>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - ULP-RISCV configuration register"]
    #[inline(always)]
    pub const fn cocpu_ctrl(self) -> COCPU_CTRL {
        unsafe { <COCPU_CTRL>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - Touch control register"]
    #[inline(always)]
    pub const fn touch_ctrl1(self) -> TOUCH_CTRL1 {
        unsafe { <TOUCH_CTRL1>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - Touch control register"]
    #[inline(always)]
    pub const fn touch_ctrl2(self) -> TOUCH_CTRL2 {
        unsafe { <TOUCH_CTRL2>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - Configure touch scan settings"]
    #[inline(always)]
    pub const fn touch_scan_ctrl(self) -> TOUCH_SCAN_CTRL {
        unsafe { <TOUCH_SCAN_CTRL>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - Configure the settings of touch sleep pad"]
    #[inline(always)]
    pub const fn touch_slp_thres(self) -> TOUCH_SLP_THRES {
        unsafe { <TOUCH_SLP_THRES>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - Configure touch approach settings"]
    #[inline(always)]
    pub const fn touch_approach(self) -> TOUCH_APPROACH {
        unsafe { <TOUCH_APPROACH>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - Configure touch filter settings"]
    #[inline(always)]
    pub const fn touch_filter_ctrl(self) -> TOUCH_FILTER_CTRL {
        unsafe { <TOUCH_FILTER_CTRL>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - configure usb control register"]
    #[inline(always)]
    pub const fn usb_conf(self) -> USB_CONF {
        unsafe { <USB_CONF>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - Configure touch timeout settings"]
    #[inline(always)]
    pub const fn touch_timeout_ctrl(self) -> TOUCH_TIMEOUT_CTRL {
        unsafe { <TOUCH_TIMEOUT_CTRL>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x124 - Stores the reject-to-sleep cause."]
    #[inline(always)]
    pub const fn slp_reject_cause(self) -> SLP_REJECT_CAUSE {
        unsafe { <SLP_REJECT_CAUSE>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x128 - RTC option register"]
    #[inline(always)]
    pub const fn options1(self) -> OPTIONS1 {
        unsafe { <OPTIONS1>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x12c - Stores the sleep-to-wakeup cause."]
    #[inline(always)]
    pub const fn slp_wakeup_cause(self) -> SLP_WAKEUP_CAUSE {
        unsafe { <SLP_WAKEUP_CAUSE>::from_ptr(self.ptr.wrapping_add(300).cast()) }
    }
    #[doc = "0x130 - Configure sleep cycle of the timer"]
    #[inline(always)]
    pub const fn ulp_cp_timer_1(self) -> ULP_CP_TIMER_1 {
        unsafe { <ULP_CP_TIMER_1>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x138 - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
}
#[doc = "Sets the power options of crystal and PLL clocks, and initiates reset by software\n\nRead-write, reset value `0x1c00_2000`. Fields: [`R`](options0::R), [`W`](options0::W)."]
pub type OPTIONS0 = crate::Reg<options0::OPTIONS0_SPEC>;
#[doc = "Sets the power options of crystal and PLL clocks, and initiates reset by software"]
pub mod options0;
#[doc = "RTC timer threshold register 0\n\nRead-write, reset value `0`. Fields: [`R`](slp_timer0::R), [`W`](slp_timer0::W)."]
pub type SLP_TIMER0 = crate::Reg<slp_timer0::SLP_TIMER0_SPEC>;
#[doc = "RTC timer threshold register 0"]
pub mod slp_timer0;
#[doc = "RTC timer threshold register 1\n\nRead-write, reset value `0`. Fields: [`R`](slp_timer1::R), [`W`](slp_timer1::W)."]
pub type SLP_TIMER1 = crate::Reg<slp_timer1::SLP_TIMER1_SPEC>;
#[doc = "RTC timer threshold register 1"]
pub mod slp_timer1;
#[doc = "RTC timer update control register\n\nRead-write, reset value `0`. Fields: [`R`](time_update::R), [`W`](time_update::W)."]
pub type TIME_UPDATE = crate::Reg<time_update::TIME_UPDATE_SPEC>;
#[doc = "RTC timer update control register"]
pub mod time_update;
#[doc = "Stores the lower 32 bits of RTC timer 0.\n\nRead-only, reset value `0`. Fields: [`R`](time_low0::R)."]
pub type TIME_LOW0 = crate::Reg<time_low0::TIME_LOW0_SPEC>;
#[doc = "Stores the lower 32 bits of RTC timer 0."]
pub mod time_low0;
#[doc = "Stores the higher 16 bits of RTC timer 0\n\nRead-only, reset value `0`. Fields: [`R`](time_high0::R)."]
pub type TIME_HIGH0 = crate::Reg<time_high0::TIME_HIGH0_SPEC>;
#[doc = "Stores the higher 16 bits of RTC timer 0"]
pub mod time_high0;
#[doc = "Configures the sleep / reject / wakeup state\n\nRead-write, reset value `0`. Fields: [`R`](state0::R), [`W`](state0::W)."]
pub type STATE0 = crate::Reg<state0::STATE0_SPEC>;
#[doc = "Configures the sleep / reject / wakeup state"]
pub mod state0;
#[doc = "Configures CPU stall options\n\nRead-write, reset value `0x2814_0403`. Fields: [`R`](timer1::R), [`W`](timer1::W)."]
pub type TIMER1 = crate::Reg<timer1::TIMER1_SPEC>;
#[doc = "Configures CPU stall options"]
pub mod timer1;
#[doc = "Configures RTC slow clock and touch controller\n\nRead-write, reset value `0x0108_0000`. Fields: [`R`](timer2::R), [`W`](timer2::W)."]
pub type TIMER2 = crate::Reg<timer2::TIMER2_SPEC>;
#[doc = "Configures RTC slow clock and touch controller"]
pub mod timer2;
#[doc = "configure some wait time for power on\n\nRead-write, reset value `0x1416_0a08`. Fields: [`R`](timer3::R), [`W`](timer3::W)."]
pub type TIMER3 = crate::Reg<timer3::TIMER3_SPEC>;
#[doc = "configure some wait time for power on"]
pub mod timer3;
#[doc = "configure some wait time for power on\n\nRead-write, reset value `0x1020_0a08`. Fields: [`R`](timer4::R), [`W`](timer4::W)."]
pub type TIMER4 = crate::Reg<timer4::TIMER4_SPEC>;
#[doc = "configure some wait time for power on"]
pub mod timer4;
#[doc = "Configures the minimal sleep cycles\n\nRead-write, reset value `0x1214_8000`. Fields: [`R`](timer5::R), [`W`](timer5::W)."]
pub type TIMER5 = crate::Reg<timer5::TIMER5_SPEC>;
#[doc = "Configures the minimal sleep cycles"]
pub mod timer5;
#[doc = "Configure minimal sleep cycles register\n\nRead-write, reset value `0x1020_0000`. Fields: [`R`](timer6::R), [`W`](timer6::W)."]
pub type TIMER6 = crate::Reg<timer6::TIMER6_SPEC>;
#[doc = "Configure minimal sleep cycles register"]
pub mod timer6;
#[doc = "Configures the power options for I2C and PLLA\n\nRead-write, reset value `0x00a4_0000`. Fields: [`R`](ana_conf::R), [`W`](ana_conf::W)."]
pub type ANA_CONF = crate::Reg<ana_conf::ANA_CONF_SPEC>;
#[doc = "Configures the power options for I2C and PLLA"]
pub mod ana_conf;
#[doc = "Indicates the CPU reset source. For more information about the reset cause, please refer to Table \\ref{table:resetreasons} in Chapter \\ref{module:ResetandClock} \\textit{\nameref{module:ResetandClock}}.\n\nRead-write, reset value `0x3000`. Fields: [`R`](reset_state::R), [`W`](reset_state::W)."]
pub type RESET_STATE = crate::Reg<reset_state::RESET_STATE_SPEC>;
#[doc = "Indicates the CPU reset source. For more information about the reset cause, please refer to Table \\ref{table:resetreasons} in Chapter \\ref{module:ResetandClock} \\textit{\nameref{module:ResetandClock}}."]
pub mod reset_state;
#[doc = "Wakeup bitmap enabling register\n\nRead-write, reset value `0x0006_0000`. Fields: [`R`](wakeup_state::R), [`W`](wakeup_state::W)."]
pub type WAKEUP_STATE = crate::Reg<wakeup_state::WAKEUP_STATE_SPEC>;
#[doc = "Wakeup bitmap enabling register"]
pub mod wakeup_state;
#[doc = "RTC interrupt enabling register\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "RTC interrupt enabling register"]
pub mod int_ena;
#[doc = "RTC interrupt raw register\n\nRead-only, reset value `0`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "RTC interrupt raw register"]
pub mod int_raw;
#[doc = "RTC interrupt state register\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "RTC interrupt state register"]
pub mod int_st;
#[doc = "RTC interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "RTC interrupt clear register"]
pub mod int_clr;
#[doc = "Reservation register 0\n\nRead-write, reset value `0`. Fields: [`R`](store0::R), [`W`](store0::W)."]
pub type STORE0 = crate::Reg<store0::STORE0_SPEC>;
#[doc = "Reservation register 0"]
pub mod store0;
pub use store0 as store1;
pub use store0 as store2;
pub use store0 as store3;
pub use STORE0 as STORE1;
pub use STORE0 as STORE2;
pub use STORE0 as STORE3;
#[doc = "32 kHz crystal oscillator configuration register\n\nRead-write, reset value `0x0006_6c80`. Fields: [`R`](ext_xtl_conf::R), [`W`](ext_xtl_conf::W)."]
pub type EXT_XTL_CONF = crate::Reg<ext_xtl_conf::EXT_XTL_CONF_SPEC>;
#[doc = "32 kHz crystal oscillator configuration register"]
pub mod ext_xtl_conf;
#[doc = "GPIO wakeup configuration register\n\nRead-write, reset value `0`. Fields: [`R`](ext_wakeup_conf::R), [`W`](ext_wakeup_conf::W)."]
pub type EXT_WAKEUP_CONF = crate::Reg<ext_wakeup_conf::EXT_WAKEUP_CONF_SPEC>;
#[doc = "GPIO wakeup configuration register"]
pub mod ext_wakeup_conf;
#[doc = "Configures sleep / reject options\n\nRead-write, reset value `0`. Fields: [`R`](slp_reject_conf::R), [`W`](slp_reject_conf::W)."]
pub type SLP_REJECT_CONF = crate::Reg<slp_reject_conf::SLP_REJECT_CONF_SPEC>;
#[doc = "Configures sleep / reject options"]
pub mod slp_reject_conf;
#[doc = "CPU sel option\n\nRead-write, reset value `0`. Fields: [`R`](cpu_period_conf::R), [`W`](cpu_period_conf::W)."]
pub type CPU_PERIOD_CONF = crate::Reg<cpu_period_conf::CPU_PERIOD_CONF_SPEC>;
#[doc = "CPU sel option"]
pub mod cpu_period_conf;
#[doc = "configure sdio active register\n\nRead-write, reset value `0`. Fields: [`R`](sdio_act_conf::R), [`W`](sdio_act_conf::W)."]
pub type SDIO_ACT_CONF = crate::Reg<sdio_act_conf::SDIO_ACT_CONF_SPEC>;
#[doc = "configure sdio active register"]
pub mod sdio_act_conf;
#[doc = "RTC clock configuration register\n\nRead-write, reset value `0x0158_3218`. Fields: [`R`](clk_conf::R), [`W`](clk_conf::W)."]
pub type CLK_CONF = crate::Reg<clk_conf::CLK_CONF_SPEC>;
#[doc = "RTC clock configuration register"]
pub mod clk_conf;
#[doc = "RTC slow clock configuration register\n\nRead-write, reset value `0x0040_0000`. Fields: [`R`](slow_clk_conf::R), [`W`](slow_clk_conf::W)."]
pub type SLOW_CLK_CONF = crate::Reg<slow_clk_conf::SLOW_CLK_CONF_SPEC>;
#[doc = "RTC slow clock configuration register"]
pub mod slow_clk_conf;
#[doc = "configure vddsdio register\n\nRead-write, reset value `0x02b0_be0a`. Fields: [`R`](sdio_conf::R), [`W`](sdio_conf::W)."]
pub type SDIO_CONF = crate::Reg<sdio_conf::SDIO_CONF_SPEC>;
#[doc = "configure vddsdio register"]
pub mod sdio_conf;
#[doc = "configure power register\n\nRead-write, reset value `0x0001_0800`. Fields: [`R`](bias_conf::R), [`W`](bias_conf::W)."]
pub type BIAS_CONF = crate::Reg<bias_conf::BIAS_CONF_SPEC>;
#[doc = "configure power register"]
pub mod bias_conf;
#[doc = "RTC/DIG regulator configuration register\n\nRead-write, reset value `0xa900_2400`. Fields: [`R`](reg::R), [`W`](reg::W)."]
pub type REG = crate::Reg<reg::REG_SPEC>;
#[doc = "RTC/DIG regulator configuration register"]
pub mod reg;
#[doc = "RTC power configuraiton register\n\nRead-write, reset value `0x0001_2925`. Fields: [`R`](pwc::R), [`W`](pwc::W)."]
pub type PWC = crate::Reg<pwc::PWC_SPEC>;
#[doc = "RTC power configuraiton register"]
pub mod pwc;
#[doc = "Digital system power configuraiton register\n\nRead-write, reset value `0x0055_5550`. Fields: [`R`](dig_pwc::R), [`W`](dig_pwc::W)."]
pub type DIG_PWC = crate::Reg<dig_pwc::DIG_PWC_SPEC>;
#[doc = "Digital system power configuraiton register"]
pub mod dig_pwc;
#[doc = "Digital system ISO configuration register\n\nRead-write, reset value `0xaaaa_5000`. Fields: [`R`](dig_iso::R), [`W`](dig_iso::W)."]
pub type DIG_ISO = crate::Reg<dig_iso::DIG_ISO_SPEC>;
#[doc = "Digital system ISO configuration register"]
pub mod dig_iso;
#[doc = "RTC watchdog configuration register\n\nRead-write, reset value `0x0001_3214`. Fields: [`R`](wdtconfig0::R), [`W`](wdtconfig0::W)."]
pub type WDTCONFIG0 = crate::Reg<wdtconfig0::WDTCONFIG0_SPEC>;
#[doc = "RTC watchdog configuration register"]
pub mod wdtconfig0;
#[doc = "Configures the hold time of RTC watchdog at level %s\n\nRead-write, reset value `0x0003_0d40`. Fields: [`R`](wdtconfig::R), [`W`](wdtconfig::W)."]
pub type WDTCONFIG = crate::Reg<wdtconfig::WDTCONFIG_SPEC>;
#[doc = "Configures the hold time of RTC watchdog at level %s"]
pub mod wdtconfig;
#[doc = "RTC watchdog SW feed configuration register\n\nWrite-only, reset value `0`. Fields: [`W`](wdtfeed::W)."]
pub type WDTFEED = crate::Reg<wdtfeed::WDTFEED_SPEC>;
#[doc = "RTC watchdog SW feed configuration register"]
pub mod wdtfeed;
#[doc = "RTC watchdog write protection configuration register\n\nRead-write, reset value `0x50d8_3aa1`. Fields: [`R`](wdtwprotect::R), [`W`](wdtwprotect::W)."]
pub type WDTWPROTECT = crate::Reg<wdtwprotect::WDTWPROTECT_SPEC>;
#[doc = "RTC watchdog write protection configuration register"]
pub mod wdtwprotect;
#[doc = "Super watchdog configuration register\n\nRead-write, reset value `0x04b0_0000`. Fields: [`R`](swd_conf::R), [`W`](swd_conf::W)."]
pub type SWD_CONF = crate::Reg<swd_conf::SWD_CONF_SPEC>;
#[doc = "Super watchdog configuration register"]
pub mod swd_conf;
#[doc = "Super watchdog write protection configuration register\n\nRead-write, reset value `0x8f1d_312a`. Fields: [`R`](swd_wprotect::R), [`W`](swd_wprotect::W)."]
pub type SWD_WPROTECT = crate::Reg<swd_wprotect::SWD_WPROTECT_SPEC>;
#[doc = "Super watchdog write protection configuration register"]
pub mod swd_wprotect;
#[doc = "CPU stall configuration register\n\nRead-write, reset value `0`. Fields: [`R`](sw_cpu_stall::R), [`W`](sw_cpu_stall::W)."]
pub type SW_CPU_STALL = crate::Reg<sw_cpu_stall::SW_CPU_STALL_SPEC>;
#[doc = "CPU stall configuration register"]
pub mod sw_cpu_stall;
pub use store0 as store4;
pub use store0 as store5;
pub use store0 as store6;
pub use store0 as store7;
pub use STORE0 as STORE4;
pub use STORE0 as STORE5;
pub use STORE0 as STORE6;
pub use STORE0 as STORE7;
#[doc = "RTC main state machine status register\n\nRead-only, reset value `0`. Fields: [`R`](low_power_st::R)."]
pub type LOW_POWER_ST = crate::Reg<low_power_st::LOW_POWER_ST_SPEC>;
#[doc = "RTC main state machine status register"]
pub mod low_power_st;
#[doc = "debug register\n\nRead-only, reset value `0`. Fields: [`R`](diag0::R)."]
pub type DIAG0 = crate::Reg<diag0::DIAG0_SPEC>;
#[doc = "debug register"]
pub mod diag0;
#[doc = "Configures the hold options for RTC GPIOs\n\nRead-write, reset value `0`. Fields: [`R`](pad_hold::R), [`W`](pad_hold::W)."]
pub type PAD_HOLD = crate::Reg<pad_hold::PAD_HOLD_SPEC>;
#[doc = "Configures the hold options for RTC GPIOs"]
pub mod pad_hold;
#[doc = "Configures the hold option for digital GPIOs\n\nRead-write, reset value `0`. Fields: [`R`](dig_pad_hold::R), [`W`](dig_pad_hold::W)."]
pub type DIG_PAD_HOLD = crate::Reg<dig_pad_hold::DIG_PAD_HOLD_SPEC>;
#[doc = "Configures the hold option for digital GPIOs"]
pub mod dig_pad_hold;
#[doc = "EXT1 wakeup configuration register\n\nRead-write, reset value `0`. Fields: [`R`](ext_wakeup1::R), [`W`](ext_wakeup1::W)."]
pub type EXT_WAKEUP1 = crate::Reg<ext_wakeup1::EXT_WAKEUP1_SPEC>;
#[doc = "EXT1 wakeup configuration register"]
pub mod ext_wakeup1;
#[doc = "EXT1 wakeup source register\n\nRead-only, reset value `0`. Fields: [`R`](ext_wakeup1_status::R)."]
pub type EXT_WAKEUP1_STATUS = crate::Reg<ext_wakeup1_status::EXT_WAKEUP1_STATUS_SPEC>;
#[doc = "EXT1 wakeup source register"]
pub mod ext_wakeup1_status;
#[doc = "Brownout configuration register\n\nRead-write, reset value `0x03ff_2ff1`. Fields: [`R`](brown_out::R), [`W`](brown_out::W)."]
pub type BROWN_OUT = crate::Reg<brown_out::BROWN_OUT_SPEC>;
#[doc = "Brownout configuration register"]
pub mod brown_out;
#[doc = "Stores the lower 32 bits of RTC timer 1\n\nRead-only, reset value `0`. Fields: [`R`](time_low1::R)."]
pub type TIME_LOW1 = crate::Reg<time_low1::TIME_LOW1_SPEC>;
#[doc = "Stores the lower 32 bits of RTC timer 1"]
pub mod time_low1;
#[doc = "Stores the higher 16 bits of RTC timer 1\n\nRead-only, reset value `0`. Fields: [`R`](time_high1::R)."]
pub type TIME_HIGH1 = crate::Reg<time_high1::TIME_HIGH1_SPEC>;
#[doc = "Stores the higher 16 bits of RTC timer 1"]
pub mod time_high1;
#[doc = "Configures the divider factor for the backup clock of 32 kHz crystal oscillator\n\nRead-write, reset value `0`. Fields: [`R`](xtal32k_clk_factor::R), [`W`](xtal32k_clk_factor::W)."]
pub type XTAL32K_CLK_FACTOR = crate::Reg<xtal32k_clk_factor::XTAL32K_CLK_FACTOR_SPEC>;
#[doc = "Configures the divider factor for the backup clock of 32 kHz crystal oscillator"]
pub mod xtal32k_clk_factor;
#[doc = "32 kHz crystal oscillator configuration register\n\nRead-write, reset value `0x0ff0_0000`. Fields: [`R`](xtal32k_conf::R), [`W`](xtal32k_conf::W)."]
pub type XTAL32K_CONF = crate::Reg<xtal32k_conf::XTAL32K_CONF_SPEC>;
#[doc = "32 kHz crystal oscillator configuration register"]
pub mod xtal32k_conf;
#[doc = "Configure coprocessor timer\n\nRead-write, reset value `0`. Fields: [`R`](ulp_cp_timer::R), [`W`](ulp_cp_timer::W)."]
pub type ULP_CP_TIMER = crate::Reg<ulp_cp_timer::ULP_CP_TIMER_SPEC>;
#[doc = "Configure coprocessor timer"]
pub mod ulp_cp_timer;
#[doc = "ULP-FSM configuration register\n\nRead-write, reset value `0x0010_0200`. Fields: [`R`](ulp_cp_ctrl::R), [`W`](ulp_cp_ctrl::W)."]
pub type ULP_CP_CTRL = crate::Reg<ulp_cp_ctrl::ULP_CP_CTRL_SPEC>;
#[doc = "ULP-FSM configuration register"]
pub mod ulp_cp_ctrl;
#[doc = "ULP-RISCV configuration register\n\nRead-write, reset value `0x008a_0810`. Fields: [`R`](cocpu_ctrl::R), [`W`](cocpu_ctrl::W)."]
pub type COCPU_CTRL = crate::Reg<cocpu_ctrl::COCPU_CTRL_SPEC>;
#[doc = "ULP-RISCV configuration register"]
pub mod cocpu_ctrl;
#[doc = "Touch control register\n\nRead-write, reset value `0x1000_0100`. Fields: [`R`](touch_ctrl1::R), [`W`](touch_ctrl1::W)."]
pub type TOUCH_CTRL1 = crate::Reg<touch_ctrl1::TOUCH_CTRL1_SPEC>;
#[doc = "Touch control register"]
pub mod touch_ctrl1;
#[doc = "Touch control register\n\nRead-write, reset value `0x0008_40cc`. Fields: [`R`](touch_ctrl2::R), [`W`](touch_ctrl2::W)."]
pub type TOUCH_CTRL2 = crate::Reg<touch_ctrl2::TOUCH_CTRL2_SPEC>;
#[doc = "Touch control register"]
pub mod touch_ctrl2;
#[doc = "Configure touch scan settings\n\nRead-write, reset value `0xf000_0102`. Fields: [`R`](touch_scan_ctrl::R), [`W`](touch_scan_ctrl::W)."]
pub type TOUCH_SCAN_CTRL = crate::Reg<touch_scan_ctrl::TOUCH_SCAN_CTRL_SPEC>;
#[doc = "Configure touch scan settings"]
pub mod touch_scan_ctrl;
#[doc = "Configure the settings of touch sleep pad\n\nRead-write, reset value `0x7800_0000`. Fields: [`R`](touch_slp_thres::R), [`W`](touch_slp_thres::W)."]
pub type TOUCH_SLP_THRES = crate::Reg<touch_slp_thres::TOUCH_SLP_THRES_SPEC>;
#[doc = "Configure the settings of touch sleep pad"]
pub mod touch_slp_thres;
#[doc = "Configure touch approach settings\n\nRead-write, reset value `0x5000_0000`. Fields: [`R`](touch_approach::R), [`W`](touch_approach::W)."]
pub type TOUCH_APPROACH = crate::Reg<touch_approach::TOUCH_APPROACH_SPEC>;
#[doc = "Configure touch approach settings"]
pub mod touch_approach;
#[doc = "Configure touch filter settings\n\nRead-write, reset value `0x96aa_8800`. Fields: [`R`](touch_filter_ctrl::R), [`W`](touch_filter_ctrl::W)."]
pub type TOUCH_FILTER_CTRL = crate::Reg<touch_filter_ctrl::TOUCH_FILTER_CTRL_SPEC>;
#[doc = "Configure touch filter settings"]
pub mod touch_filter_ctrl;
#[doc = "configure usb control register\n\nRead-write, reset value `0`. Fields: [`R`](usb_conf::R), [`W`](usb_conf::W)."]
pub type USB_CONF = crate::Reg<usb_conf::USB_CONF_SPEC>;
#[doc = "configure usb control register"]
pub mod usb_conf;
#[doc = "Configure touch timeout settings\n\nRead-write, reset value `0x007f_ffff`. Fields: [`R`](touch_timeout_ctrl::R), [`W`](touch_timeout_ctrl::W)."]
pub type TOUCH_TIMEOUT_CTRL = crate::Reg<touch_timeout_ctrl::TOUCH_TIMEOUT_CTRL_SPEC>;
#[doc = "Configure touch timeout settings"]
pub mod touch_timeout_ctrl;
#[doc = "Stores the reject-to-sleep cause.\n\nRead-only, reset value `0`. Fields: [`R`](slp_reject_cause::R)."]
pub type SLP_REJECT_CAUSE = crate::Reg<slp_reject_cause::SLP_REJECT_CAUSE_SPEC>;
#[doc = "Stores the reject-to-sleep cause."]
pub mod slp_reject_cause;
#[doc = "RTC option register\n\nRead-write, reset value `0`. Fields: [`R`](options1::R), [`W`](options1::W)."]
pub type OPTIONS1 = crate::Reg<options1::OPTIONS1_SPEC>;
#[doc = "RTC option register"]
pub mod options1;
#[doc = "Stores the sleep-to-wakeup cause.\n\nRead-only, reset value `0`. Fields: [`R`](slp_wakeup_cause::R)."]
pub type SLP_WAKEUP_CAUSE = crate::Reg<slp_wakeup_cause::SLP_WAKEUP_CAUSE_SPEC>;
#[doc = "Stores the sleep-to-wakeup cause."]
pub mod slp_wakeup_cause;
#[doc = "Configure sleep cycle of the timer\n\nRead-write, reset value `0xc800`. Fields: [`R`](ulp_cp_timer_1::R), [`W`](ulp_cp_timer_1::W)."]
pub type ULP_CP_TIMER_1 = crate::Reg<ulp_cp_timer_1::ULP_CP_TIMER_1_SPEC>;
#[doc = "Configure sleep cycle of the timer"]
pub mod ulp_cp_timer_1;
pub use crate::aes::{date, DATE};
