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
    #[doc = "0x00 - RTC common configure register"]
    #[inline(always)]
    pub const fn options0(self) -> OPTIONS0 {
        unsafe { <OPTIONS0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - configure min sleep time"]
    #[inline(always)]
    pub const fn slp_timer0(self) -> SLP_TIMER0 {
        unsafe { <SLP_TIMER0>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - configure sleep time hi"]
    #[inline(always)]
    pub const fn slp_timer1(self) -> SLP_TIMER1 {
        unsafe { <SLP_TIMER1>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - update rtc main timer"]
    #[inline(always)]
    pub const fn time_update(self) -> TIME_UPDATE {
        unsafe { <TIME_UPDATE>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - read rtc_main timer low bits"]
    #[inline(always)]
    pub const fn time_low0(self) -> TIME_LOW0 {
        unsafe { <TIME_LOW0>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - read rtc_main timer high bits"]
    #[inline(always)]
    pub const fn time_high0(self) -> TIME_HIGH0 {
        unsafe { <TIME_HIGH0>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - configure chip sleep"]
    #[inline(always)]
    pub const fn state0(self) -> STATE0 {
        unsafe { <STATE0>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - rtc state wait time"]
    #[inline(always)]
    pub const fn timer1(self) -> TIMER1 {
        unsafe { <TIMER1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - rtc monitor state delay time"]
    #[inline(always)]
    pub const fn timer2(self) -> TIMER2 {
        unsafe { <TIMER2>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - No public"]
    #[inline(always)]
    pub const fn timer3(self) -> TIMER3 {
        unsafe { <TIMER3>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - No public"]
    #[inline(always)]
    pub const fn timer4(self) -> TIMER4 {
        unsafe { <TIMER4>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - configure min sleep time"]
    #[inline(always)]
    pub const fn timer5(self) -> TIMER5 {
        unsafe { <TIMER5>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - No public"]
    #[inline(always)]
    pub const fn timer6(self) -> TIMER6 {
        unsafe { <TIMER6>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - analog configure register"]
    #[inline(always)]
    pub const fn ana_conf(self) -> ANA_CONF {
        unsafe { <ANA_CONF>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - get reset state"]
    #[inline(always)]
    pub const fn reset_state(self) -> RESET_STATE {
        unsafe { <RESET_STATE>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - configure wakeup state"]
    #[inline(always)]
    pub const fn wakeup_state(self) -> WAKEUP_STATE {
        unsafe { <WAKEUP_STATE>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - configure rtc interrupt register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - rtc interrupt register"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - rtc interrupt register"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - rtc interrupt register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - Reserved register"]
    #[inline(always)]
    pub const fn store0(self) -> STORE0 {
        unsafe { <STORE0>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - Reserved register"]
    #[inline(always)]
    pub const fn store1(self) -> STORE1 {
        unsafe { <STORE1>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - Reserved register"]
    #[inline(always)]
    pub const fn store2(self) -> STORE2 {
        unsafe { <STORE2>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - Reserved register"]
    #[inline(always)]
    pub const fn store3(self) -> STORE3 {
        unsafe { <STORE3>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - Reserved register"]
    #[inline(always)]
    pub const fn ext_xtl_conf(self) -> EXT_XTL_CONF {
        unsafe { <EXT_XTL_CONF>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - ext wakeup configure"]
    #[inline(always)]
    pub const fn ext_wakeup_conf(self) -> EXT_WAKEUP_CONF {
        unsafe { <EXT_WAKEUP_CONF>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - reject sleep register"]
    #[inline(always)]
    pub const fn slp_reject_conf(self) -> SLP_REJECT_CONF {
        unsafe { <SLP_REJECT_CONF>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - conigure cpu freq"]
    #[inline(always)]
    pub const fn cpu_period_conf(self) -> CPU_PERIOD_CONF {
        unsafe { <CPU_PERIOD_CONF>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - No public"]
    #[inline(always)]
    pub const fn sdio_act_conf(self) -> SDIO_ACT_CONF {
        unsafe { <SDIO_ACT_CONF>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - configure clock register"]
    #[inline(always)]
    pub const fn clk_conf(self) -> CLK_CONF {
        unsafe { <CLK_CONF>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - configure slow clk"]
    #[inline(always)]
    pub const fn slow_clk_conf(self) -> SLOW_CLK_CONF {
        unsafe { <SLOW_CLK_CONF>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - configure flash power"]
    #[inline(always)]
    pub const fn sdio_conf(self) -> SDIO_CONF {
        unsafe { <SDIO_CONF>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - No public"]
    #[inline(always)]
    pub const fn bias_conf(self) -> BIAS_CONF {
        unsafe { <BIAS_CONF>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - configure rtc regulator"]
    #[inline(always)]
    pub const fn rtc(self) -> RTC {
        unsafe { <RTC>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - configure rtc power"]
    #[inline(always)]
    pub const fn pwc(self) -> PWC {
        unsafe { <PWC>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - No public"]
    #[inline(always)]
    pub const fn regulator_drv_ctrl(self) -> REGULATOR_DRV_CTRL {
        unsafe { <REGULATOR_DRV_CTRL>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - configure digital power"]
    #[inline(always)]
    pub const fn dig_pwc(self) -> DIG_PWC {
        unsafe { <DIG_PWC>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - congigure digital power isolation"]
    #[inline(always)]
    pub const fn dig_iso(self) -> DIG_ISO {
        unsafe { <DIG_ISO>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - configure rtc watch dog"]
    #[inline(always)]
    pub const fn wdtconfig0(self) -> WDTCONFIG0 {
        unsafe { <WDTCONFIG0>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c..0xac - WDT configuration register"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `WDTCONFIG1` register.</div>"]
    #[inline(always)]
    pub const fn wdtconfig(self, n: usize) -> WDTCONFIG {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <WDTCONFIG>::from_ptr(self.ptr.wrapping_add(156 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x9c..0xac - WDT configuration register"]
    #[inline(always)]
    pub fn wdtconfig_iter(self) -> crate::ArrayIter<WDTCONFIG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(156), 4, 4) }
    }
    #[doc = "0xac - rtc wdt feed"]
    #[inline(always)]
    pub const fn wdtfeed(self) -> WDTFEED {
        unsafe { <WDTFEED>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - configure rtc watch dog"]
    #[inline(always)]
    pub const fn wdtwprotect(self) -> WDTWPROTECT {
        unsafe { <WDTWPROTECT>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - congfigure super watch dog"]
    #[inline(always)]
    pub const fn swd_conf(self) -> SWD_CONF {
        unsafe { <SWD_CONF>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - super watch dog key"]
    #[inline(always)]
    pub const fn swd_wprotect(self) -> SWD_WPROTECT {
        unsafe { <SWD_WPROTECT>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - configure cpu stall by sw"]
    #[inline(always)]
    pub const fn sw_cpu_stall(self) -> SW_CPU_STALL {
        unsafe { <SW_CPU_STALL>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - reserved register"]
    #[inline(always)]
    pub const fn store4(self) -> STORE4 {
        unsafe { <STORE4>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - reserved register"]
    #[inline(always)]
    pub const fn store5(self) -> STORE5 {
        unsafe { <STORE5>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - reserved register"]
    #[inline(always)]
    pub const fn store6(self) -> STORE6 {
        unsafe { <STORE6>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - reserved register"]
    #[inline(always)]
    pub const fn store7(self) -> STORE7 {
        unsafe { <STORE7>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - reserved register"]
    #[inline(always)]
    pub const fn low_power_st(self) -> LOW_POWER_ST {
        unsafe { <LOW_POWER_ST>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - No public"]
    #[inline(always)]
    pub const fn diag0(self) -> DIAG0 {
        unsafe { <DIAG0>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - rtc pad hold configure"]
    #[inline(always)]
    pub const fn pad_hold(self) -> PAD_HOLD {
        unsafe { <PAD_HOLD>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - configure digtal pad hold"]
    #[inline(always)]
    pub const fn dig_pad_hold(self) -> DIG_PAD_HOLD {
        unsafe { <DIG_PAD_HOLD>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - configure ext1 wakeup"]
    #[inline(always)]
    pub const fn ext_wakeup1(self) -> EXT_WAKEUP1 {
        unsafe { <EXT_WAKEUP1>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - check ext wakeup1 status"]
    #[inline(always)]
    pub const fn ext_wakeup1_status(self) -> EXT_WAKEUP1_STATUS {
        unsafe { <EXT_WAKEUP1_STATUS>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - congfigure brownout"]
    #[inline(always)]
    pub const fn brown_out(self) -> BROWN_OUT {
        unsafe { <BROWN_OUT>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - RTC timer low 32 bits"]
    #[inline(always)]
    pub const fn time_low1(self) -> TIME_LOW1 {
        unsafe { <TIME_LOW1>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - RTC timer high 16 bits"]
    #[inline(always)]
    pub const fn time_high1(self) -> TIME_HIGH1 {
        unsafe { <TIME_HIGH1>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - xtal 32k watch dog backup clock factor"]
    #[inline(always)]
    pub const fn xtal32k_clk_factor(self) -> XTAL32K_CLK_FACTOR {
        unsafe { <XTAL32K_CLK_FACTOR>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - configure xtal32k"]
    #[inline(always)]
    pub const fn xtal32k_conf(self) -> XTAL32K_CONF {
        unsafe { <XTAL32K_CONF>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - configure ulp"]
    #[inline(always)]
    pub const fn ulp_cp_timer(self) -> ULP_CP_TIMER {
        unsafe { <ULP_CP_TIMER>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - configure ulp"]
    #[inline(always)]
    pub const fn ulp_cp_ctrl(self) -> ULP_CP_CTRL {
        unsafe { <ULP_CP_CTRL>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - configure ulp-riscv"]
    #[inline(always)]
    pub const fn cocpu_ctrl(self) -> COCPU_CTRL {
        unsafe { <COCPU_CTRL>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - configure touch controller"]
    #[inline(always)]
    pub const fn touch_ctrl1(self) -> TOUCH_CTRL1 {
        unsafe { <TOUCH_CTRL1>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - configure touch controller"]
    #[inline(always)]
    pub const fn touch_ctrl2(self) -> TOUCH_CTRL2 {
        unsafe { <TOUCH_CTRL2>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - configure touch controller"]
    #[inline(always)]
    pub const fn touch_scan_ctrl(self) -> TOUCH_SCAN_CTRL {
        unsafe { <TOUCH_SCAN_CTRL>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - configure touch controller"]
    #[inline(always)]
    pub const fn touch_slp_thres(self) -> TOUCH_SLP_THRES {
        unsafe { <TOUCH_SLP_THRES>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - configure touch controller"]
    #[inline(always)]
    pub const fn touch_approach(self) -> TOUCH_APPROACH {
        unsafe { <TOUCH_APPROACH>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - configure touch controller"]
    #[inline(always)]
    pub const fn touch_filter_ctrl(self) -> TOUCH_FILTER_CTRL {
        unsafe { <TOUCH_FILTER_CTRL>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - usb configure"]
    #[inline(always)]
    pub const fn usb_conf(self) -> USB_CONF {
        unsafe { <USB_CONF>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x124 - configure touch controller"]
    #[inline(always)]
    pub const fn touch_timeout_ctrl(self) -> TOUCH_TIMEOUT_CTRL {
        unsafe { <TOUCH_TIMEOUT_CTRL>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x128 - get reject casue"]
    #[inline(always)]
    pub const fn slp_reject_cause(self) -> SLP_REJECT_CAUSE {
        unsafe { <SLP_REJECT_CAUSE>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x12c - rtc common configure"]
    #[inline(always)]
    pub const fn option1(self) -> OPTION1 {
        unsafe { <OPTION1>::from_ptr(self.ptr.wrapping_add(300).cast()) }
    }
    #[doc = "0x130 - get wakeup cause"]
    #[inline(always)]
    pub const fn slp_wakeup_cause(self) -> SLP_WAKEUP_CAUSE {
        unsafe { <SLP_WAKEUP_CAUSE>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x134 - configure ulp sleep time"]
    #[inline(always)]
    pub const fn ulp_cp_timer_1(self) -> ULP_CP_TIMER_1 {
        unsafe { <ULP_CP_TIMER_1>::from_ptr(self.ptr.wrapping_add(308).cast()) }
    }
    #[doc = "0x138 - oneset rtc interrupt"]
    #[inline(always)]
    pub const fn int_ena_rtc_w1ts(self) -> INT_ENA_RTC_W1TS {
        unsafe { <INT_ENA_RTC_W1TS>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x13c - oneset clr rtc interrupt enable"]
    #[inline(always)]
    pub const fn int_ena_rtc_w1tc(self) -> INT_ENA_RTC_W1TC {
        unsafe { <INT_ENA_RTC_W1TC>::from_ptr(self.ptr.wrapping_add(316).cast()) }
    }
    #[doc = "0x140 - configure retention"]
    #[inline(always)]
    pub const fn retention_ctrl(self) -> RETENTION_CTRL {
        unsafe { <RETENTION_CTRL>::from_ptr(self.ptr.wrapping_add(320).cast()) }
    }
    #[doc = "0x144 - configure power glitch"]
    #[inline(always)]
    pub const fn pg_ctrl(self) -> PG_CTRL {
        unsafe { <PG_CTRL>::from_ptr(self.ptr.wrapping_add(324).cast()) }
    }
    #[doc = "0x148 - No public"]
    #[inline(always)]
    pub const fn fib_sel(self) -> FIB_SEL {
        unsafe { <FIB_SEL>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x14c - configure touch dac"]
    #[inline(always)]
    pub const fn touch_dac(self) -> TOUCH_DAC {
        unsafe { <TOUCH_DAC>::from_ptr(self.ptr.wrapping_add(332).cast()) }
    }
    #[doc = "0x150 - configure touch dac"]
    #[inline(always)]
    pub const fn touch_dac1(self) -> TOUCH_DAC1 {
        unsafe { <TOUCH_DAC1>::from_ptr(self.ptr.wrapping_add(336).cast()) }
    }
    #[doc = "0x154 - configure ulp diable"]
    #[inline(always)]
    pub const fn cocpu_disable(self) -> COCPU_DISABLE {
        unsafe { <COCPU_DISABLE>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x1fc - version register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
}
#[doc = "RTC common configure register\n\nRead-write, reset value `0x1c00_a000`. Fields: [`R`](options0::R), [`W`](options0::W)."]
pub type OPTIONS0 = crate::Reg<options0::OPTIONS0_SPEC>;
#[doc = "RTC common configure register"]
pub mod options0;
#[doc = "configure min sleep time\n\nRead-write, reset value `0`. Fields: [`R`](slp_timer0::R), [`W`](slp_timer0::W)."]
pub type SLP_TIMER0 = crate::Reg<slp_timer0::SLP_TIMER0_SPEC>;
#[doc = "configure min sleep time"]
pub mod slp_timer0;
#[doc = "configure sleep time hi\n\nRead-write, reset value `0`. Fields: [`R`](slp_timer1::R), [`W`](slp_timer1::W)."]
pub type SLP_TIMER1 = crate::Reg<slp_timer1::SLP_TIMER1_SPEC>;
#[doc = "configure sleep time hi"]
pub mod slp_timer1;
#[doc = "update rtc main timer\n\nRead-write, reset value `0`. Fields: [`R`](time_update::R), [`W`](time_update::W)."]
pub type TIME_UPDATE = crate::Reg<time_update::TIME_UPDATE_SPEC>;
#[doc = "update rtc main timer"]
pub mod time_update;
#[doc = "read rtc_main timer low bits\n\nRead-only, reset value `0`. Fields: [`R`](time_low0::R)."]
pub type TIME_LOW0 = crate::Reg<time_low0::TIME_LOW0_SPEC>;
#[doc = "read rtc_main timer low bits"]
pub mod time_low0;
#[doc = "read rtc_main timer high bits\n\nRead-only, reset value `0`. Fields: [`R`](time_high0::R)."]
pub type TIME_HIGH0 = crate::Reg<time_high0::TIME_HIGH0_SPEC>;
#[doc = "read rtc_main timer high bits"]
pub mod time_high0;
#[doc = "configure chip sleep\n\nRead-write, reset value `0`. Fields: [`R`](state0::R), [`W`](state0::W)."]
pub type STATE0 = crate::Reg<state0::STATE0_SPEC>;
#[doc = "configure chip sleep"]
pub mod state0;
#[doc = "rtc state wait time\n\nRead-write, reset value `0x2814_0403`. Fields: [`R`](timer1::R), [`W`](timer1::W)."]
pub type TIMER1 = crate::Reg<timer1::TIMER1_SPEC>;
#[doc = "rtc state wait time"]
pub mod timer1;
#[doc = "rtc monitor state delay time\n\nRead-write, reset value `0x0108_0000`. Fields: [`R`](timer2::R), [`W`](timer2::W)."]
pub type TIMER2 = crate::Reg<timer2::TIMER2_SPEC>;
#[doc = "rtc monitor state delay time"]
pub mod timer2;
#[doc = "No public\n\nRead-write, reset value `0x1416_0a08`. Fields: [`R`](timer3::R), [`W`](timer3::W)."]
pub type TIMER3 = crate::Reg<timer3::TIMER3_SPEC>;
#[doc = "No public"]
pub mod timer3;
#[doc = "No public\n\nRead-write, reset value `0x1020_0a08`. Fields: [`R`](timer4::R), [`W`](timer4::W)."]
pub type TIMER4 = crate::Reg<timer4::TIMER4_SPEC>;
#[doc = "No public"]
pub mod timer4;
#[doc = "configure min sleep time\n\nRead-write, reset value `0x8000`. Fields: [`R`](timer5::R), [`W`](timer5::W)."]
pub type TIMER5 = crate::Reg<timer5::TIMER5_SPEC>;
#[doc = "configure min sleep time"]
pub mod timer5;
#[doc = "No public\n\nRead-write, reset value `0x1020_0a08`. Fields: [`R`](timer6::R), [`W`](timer6::W)."]
pub type TIMER6 = crate::Reg<timer6::TIMER6_SPEC>;
#[doc = "No public"]
pub mod timer6;
#[doc = "analog configure register\n\nRead-write, reset value `0x0044_0000`. Fields: [`R`](ana_conf::R), [`W`](ana_conf::W)."]
pub type ANA_CONF = crate::Reg<ana_conf::ANA_CONF_SPEC>;
#[doc = "analog configure register"]
pub mod ana_conf;
#[doc = "get reset state\n\nRead-write, reset value `0x3000`. Fields: [`R`](reset_state::R), [`W`](reset_state::W)."]
pub type RESET_STATE = crate::Reg<reset_state::RESET_STATE_SPEC>;
#[doc = "get reset state"]
pub mod reset_state;
#[doc = "configure wakeup state\n\nRead-write, reset value `0x0006_0000`. Fields: [`R`](wakeup_state::R), [`W`](wakeup_state::W)."]
pub type WAKEUP_STATE = crate::Reg<wakeup_state::WAKEUP_STATE_SPEC>;
#[doc = "configure wakeup state"]
pub mod wakeup_state;
#[doc = "configure rtc interrupt register\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "configure rtc interrupt register"]
pub mod int_ena;
#[doc = "rtc interrupt register\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "rtc interrupt register"]
pub mod int_raw;
#[doc = "rtc interrupt register\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "rtc interrupt register"]
pub mod int_st;
#[doc = "rtc interrupt register\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "rtc interrupt register"]
pub mod int_clr;
#[doc = "Reserved register\n\nRead-write, reset value `0`. Fields: [`R`](store0::R), [`W`](store0::W)."]
pub type STORE0 = crate::Reg<store0::STORE0_SPEC>;
#[doc = "Reserved register"]
pub mod store0;
pub use store0 as store1;
pub use store0 as store2;
pub use store0 as store3;
pub use STORE0 as STORE1;
pub use STORE0 as STORE2;
pub use STORE0 as STORE3;
#[doc = "Reserved register\n\nRead-write, reset value `0x0006_6c80`. Fields: [`R`](ext_xtl_conf::R), [`W`](ext_xtl_conf::W)."]
pub type EXT_XTL_CONF = crate::Reg<ext_xtl_conf::EXT_XTL_CONF_SPEC>;
#[doc = "Reserved register"]
pub mod ext_xtl_conf;
#[doc = "ext wakeup configure\n\nRead-write, reset value `0`. Fields: [`R`](ext_wakeup_conf::R), [`W`](ext_wakeup_conf::W)."]
pub type EXT_WAKEUP_CONF = crate::Reg<ext_wakeup_conf::EXT_WAKEUP_CONF_SPEC>;
#[doc = "ext wakeup configure"]
pub mod ext_wakeup_conf;
#[doc = "reject sleep register\n\nRead-write, reset value `0`. Fields: [`R`](slp_reject_conf::R), [`W`](slp_reject_conf::W)."]
pub type SLP_REJECT_CONF = crate::Reg<slp_reject_conf::SLP_REJECT_CONF_SPEC>;
#[doc = "reject sleep register"]
pub mod slp_reject_conf;
#[doc = "conigure cpu freq\n\nRead-write, reset value `0`. Fields: [`R`](cpu_period_conf::R), [`W`](cpu_period_conf::W)."]
pub type CPU_PERIOD_CONF = crate::Reg<cpu_period_conf::CPU_PERIOD_CONF_SPEC>;
#[doc = "conigure cpu freq"]
pub mod cpu_period_conf;
#[doc = "No public\n\nRead-write, reset value `0`. Fields: [`R`](sdio_act_conf::R), [`W`](sdio_act_conf::W)."]
pub type SDIO_ACT_CONF = crate::Reg<sdio_act_conf::SDIO_ACT_CONF_SPEC>;
#[doc = "No public"]
pub mod sdio_act_conf;
#[doc = "configure clock register\n\nRead-write, reset value `0x1158_321c`. Fields: [`R`](clk_conf::R), [`W`](clk_conf::W)."]
pub type CLK_CONF = crate::Reg<clk_conf::CLK_CONF_SPEC>;
#[doc = "configure clock register"]
pub mod clk_conf;
#[doc = "configure slow clk\n\nRead-write, reset value `0x0040_0000`. Fields: [`R`](slow_clk_conf::R), [`W`](slow_clk_conf::W)."]
pub type SLOW_CLK_CONF = crate::Reg<slow_clk_conf::SLOW_CLK_CONF_SPEC>;
#[doc = "configure slow clk"]
pub mod slow_clk_conf;
#[doc = "configure flash power\n\nRead-write, reset value `0x0ab0_be0a`. Fields: [`R`](sdio_conf::R), [`W`](sdio_conf::W)."]
pub type SDIO_CONF = crate::Reg<sdio_conf::SDIO_CONF_SPEC>;
#[doc = "configure flash power"]
pub mod sdio_conf;
#[doc = "No public\n\nRead-write, reset value `0x0001_0800`. Fields: [`R`](bias_conf::R), [`W`](bias_conf::W)."]
pub type BIAS_CONF = crate::Reg<bias_conf::BIAS_CONF_SPEC>;
#[doc = "No public"]
pub mod bias_conf;
#[doc = "configure rtc regulator\n\nRead-write, reset value `0xa000_0000`. Fields: [`R`](rtc::R), [`W`](rtc::W)."]
pub type RTC = crate::Reg<rtc::RTC_SPEC>;
#[doc = "configure rtc regulator"]
pub mod rtc;
#[doc = "configure rtc power\n\nRead-write, reset value `0x0925`. Fields: [`R`](pwc::R), [`W`](pwc::W)."]
pub type PWC = crate::Reg<pwc::PWC_SPEC>;
#[doc = "configure rtc power"]
pub mod pwc;
#[doc = "No public\n\nRead-write, reset value `0`. Fields: [`R`](regulator_drv_ctrl::R), [`W`](regulator_drv_ctrl::W)."]
pub type REGULATOR_DRV_CTRL = crate::Reg<regulator_drv_ctrl::REGULATOR_DRV_CTRL_SPEC>;
#[doc = "No public"]
pub mod regulator_drv_ctrl;
#[doc = "configure digital power\n\nRead-write, reset value `0x0054_5010`. Fields: [`R`](dig_pwc::R), [`W`](dig_pwc::W)."]
pub type DIG_PWC = crate::Reg<dig_pwc::DIG_PWC_SPEC>;
#[doc = "configure digital power"]
pub mod dig_pwc;
#[doc = "congigure digital power isolation\n\nRead-write, reset value `0xaa80_5080`. Fields: [`R`](dig_iso::R), [`W`](dig_iso::W)."]
pub type DIG_ISO = crate::Reg<dig_iso::DIG_ISO_SPEC>;
#[doc = "congigure digital power isolation"]
pub mod dig_iso;
#[doc = "configure rtc watch dog\n\nRead-write, reset value `0x0001_3214`. Fields: [`R`](wdtconfig0::R), [`W`](wdtconfig0::W)."]
pub type WDTCONFIG0 = crate::Reg<wdtconfig0::WDTCONFIG0_SPEC>;
#[doc = "configure rtc watch dog"]
pub mod wdtconfig0;
#[doc = "WDT configuration register\n\nRead-write, reset value `0x0003_0d40`. Fields: [`R`](wdtconfig::R), [`W`](wdtconfig::W)."]
pub type WDTCONFIG = crate::Reg<wdtconfig::WDTCONFIG_SPEC>;
#[doc = "WDT configuration register"]
pub mod wdtconfig;
#[doc = "rtc wdt feed\n\nWrite-only, reset value `0`. Fields: [`W`](wdtfeed::W)."]
pub type WDTFEED = crate::Reg<wdtfeed::WDTFEED_SPEC>;
#[doc = "rtc wdt feed"]
pub mod wdtfeed;
#[doc = "configure rtc watch dog\n\nRead-write, reset value `0x50d8_3aa1`. Fields: [`R`](wdtwprotect::R), [`W`](wdtwprotect::W)."]
pub type WDTWPROTECT = crate::Reg<wdtwprotect::WDTWPROTECT_SPEC>;
#[doc = "configure rtc watch dog"]
pub mod wdtwprotect;
#[doc = "congfigure super watch dog\n\nRead-write, reset value `0x04b0_0000`. Fields: [`R`](swd_conf::R), [`W`](swd_conf::W)."]
pub type SWD_CONF = crate::Reg<swd_conf::SWD_CONF_SPEC>;
#[doc = "congfigure super watch dog"]
pub mod swd_conf;
#[doc = "super watch dog key\n\nRead-write, reset value `0x8f1d_312a`. Fields: [`R`](swd_wprotect::R), [`W`](swd_wprotect::W)."]
pub type SWD_WPROTECT = crate::Reg<swd_wprotect::SWD_WPROTECT_SPEC>;
#[doc = "super watch dog key"]
pub mod swd_wprotect;
#[doc = "configure cpu stall by sw\n\nRead-write, reset value `0`. Fields: [`R`](sw_cpu_stall::R), [`W`](sw_cpu_stall::W)."]
pub type SW_CPU_STALL = crate::Reg<sw_cpu_stall::SW_CPU_STALL_SPEC>;
#[doc = "configure cpu stall by sw"]
pub mod sw_cpu_stall;
pub use store0 as store4;
pub use store0 as store5;
pub use store0 as store6;
pub use store0 as store7;
pub use STORE0 as STORE4;
pub use STORE0 as STORE5;
pub use STORE0 as STORE6;
pub use STORE0 as STORE7;
#[doc = "reserved register\n\nRead-only, reset value `0`. Fields: [`R`](low_power_st::R)."]
pub type LOW_POWER_ST = crate::Reg<low_power_st::LOW_POWER_ST_SPEC>;
#[doc = "reserved register"]
pub mod low_power_st;
#[doc = "No public\n\nRead-only, reset value `0`. Fields: [`R`](diag0::R)."]
pub type DIAG0 = crate::Reg<diag0::DIAG0_SPEC>;
#[doc = "No public"]
pub mod diag0;
#[doc = "rtc pad hold configure\n\nRead-write, reset value `0`. Fields: [`R`](pad_hold::R), [`W`](pad_hold::W)."]
pub type PAD_HOLD = crate::Reg<pad_hold::PAD_HOLD_SPEC>;
#[doc = "rtc pad hold configure"]
pub mod pad_hold;
#[doc = "configure digtal pad hold\n\nRead-write, reset value `0`. Fields: [`R`](dig_pad_hold::R), [`W`](dig_pad_hold::W)."]
pub type DIG_PAD_HOLD = crate::Reg<dig_pad_hold::DIG_PAD_HOLD_SPEC>;
#[doc = "configure digtal pad hold"]
pub mod dig_pad_hold;
#[doc = "configure ext1 wakeup\n\nRead-write, reset value `0`. Fields: [`R`](ext_wakeup1::R), [`W`](ext_wakeup1::W)."]
pub type EXT_WAKEUP1 = crate::Reg<ext_wakeup1::EXT_WAKEUP1_SPEC>;
#[doc = "configure ext1 wakeup"]
pub mod ext_wakeup1;
#[doc = "check ext wakeup1 status\n\nRead-only, reset value `0`. Fields: [`R`](ext_wakeup1_status::R)."]
pub type EXT_WAKEUP1_STATUS = crate::Reg<ext_wakeup1_status::EXT_WAKEUP1_STATUS_SPEC>;
#[doc = "check ext wakeup1 status"]
pub mod ext_wakeup1_status;
#[doc = "congfigure brownout\n\nRead-write, reset value `0x43ff_0010`. Fields: [`R`](brown_out::R), [`W`](brown_out::W)."]
pub type BROWN_OUT = crate::Reg<brown_out::BROWN_OUT_SPEC>;
#[doc = "congfigure brownout"]
pub mod brown_out;
#[doc = "RTC timer low 32 bits\n\nRead-only, reset value `0`. Fields: [`R`](time_low1::R)."]
pub type TIME_LOW1 = crate::Reg<time_low1::TIME_LOW1_SPEC>;
#[doc = "RTC timer low 32 bits"]
pub mod time_low1;
#[doc = "RTC timer high 16 bits\n\nRead-only, reset value `0`. Fields: [`R`](time_high1::R)."]
pub type TIME_HIGH1 = crate::Reg<time_high1::TIME_HIGH1_SPEC>;
#[doc = "RTC timer high 16 bits"]
pub mod time_high1;
#[doc = "xtal 32k watch dog backup clock factor\n\nRead-write, reset value `0`. Fields: [`R`](xtal32k_clk_factor::R), [`W`](xtal32k_clk_factor::W)."]
pub type XTAL32K_CLK_FACTOR = crate::Reg<xtal32k_clk_factor::XTAL32K_CLK_FACTOR_SPEC>;
#[doc = "xtal 32k watch dog backup clock factor"]
pub mod xtal32k_clk_factor;
#[doc = "configure xtal32k\n\nRead-write, reset value `0x0ff0_0000`. Fields: [`R`](xtal32k_conf::R), [`W`](xtal32k_conf::W)."]
pub type XTAL32K_CONF = crate::Reg<xtal32k_conf::XTAL32K_CONF_SPEC>;
#[doc = "configure xtal32k"]
pub mod xtal32k_conf;
#[doc = "configure ulp\n\nRead-write, reset value `0`. Fields: [`R`](ulp_cp_timer::R), [`W`](ulp_cp_timer::W)."]
pub type ULP_CP_TIMER = crate::Reg<ulp_cp_timer::ULP_CP_TIMER_SPEC>;
#[doc = "configure ulp"]
pub mod ulp_cp_timer;
#[doc = "configure ulp\n\nRead-write, reset value `0x0010_0200`. Fields: [`R`](ulp_cp_ctrl::R), [`W`](ulp_cp_ctrl::W)."]
pub type ULP_CP_CTRL = crate::Reg<ulp_cp_ctrl::ULP_CP_CTRL_SPEC>;
#[doc = "configure ulp"]
pub mod ulp_cp_ctrl;
#[doc = "configure ulp-riscv\n\nRead-write, reset value `0x008a_0810`. Fields: [`R`](cocpu_ctrl::R), [`W`](cocpu_ctrl::W)."]
pub type COCPU_CTRL = crate::Reg<cocpu_ctrl::COCPU_CTRL_SPEC>;
#[doc = "configure ulp-riscv"]
pub mod cocpu_ctrl;
#[doc = "configure touch controller\n\nRead-write, reset value `0x1000_0100`. Fields: [`R`](touch_ctrl1::R), [`W`](touch_ctrl1::W)."]
pub type TOUCH_CTRL1 = crate::Reg<touch_ctrl1::TOUCH_CTRL1_SPEC>;
#[doc = "configure touch controller"]
pub mod touch_ctrl1;
#[doc = "configure touch controller\n\nRead-write, reset value `0x0008_40cc`. Fields: [`R`](touch_ctrl2::R), [`W`](touch_ctrl2::W)."]
pub type TOUCH_CTRL2 = crate::Reg<touch_ctrl2::TOUCH_CTRL2_SPEC>;
#[doc = "configure touch controller"]
pub mod touch_ctrl2;
#[doc = "configure touch controller\n\nRead-write, reset value `0xf000_0102`. Fields: [`R`](touch_scan_ctrl::R), [`W`](touch_scan_ctrl::W)."]
pub type TOUCH_SCAN_CTRL = crate::Reg<touch_scan_ctrl::TOUCH_SCAN_CTRL_SPEC>;
#[doc = "configure touch controller"]
pub mod touch_scan_ctrl;
#[doc = "configure touch controller\n\nRead-write, reset value `0x7800_0000`. Fields: [`R`](touch_slp_thres::R), [`W`](touch_slp_thres::W)."]
pub type TOUCH_SLP_THRES = crate::Reg<touch_slp_thres::TOUCH_SLP_THRES_SPEC>;
#[doc = "configure touch controller"]
pub mod touch_slp_thres;
#[doc = "configure touch controller\n\nRead-write, reset value `0x5000_0000`. Fields: [`R`](touch_approach::R), [`W`](touch_approach::W)."]
pub type TOUCH_APPROACH = crate::Reg<touch_approach::TOUCH_APPROACH_SPEC>;
#[doc = "configure touch controller"]
pub mod touch_approach;
#[doc = "configure touch controller\n\nRead-write, reset value `0x96aa_8800`. Fields: [`R`](touch_filter_ctrl::R), [`W`](touch_filter_ctrl::W)."]
pub type TOUCH_FILTER_CTRL = crate::Reg<touch_filter_ctrl::TOUCH_FILTER_CTRL_SPEC>;
#[doc = "configure touch controller"]
pub mod touch_filter_ctrl;
#[doc = "usb configure\n\nRead-write, reset value `0`. Fields: [`R`](usb_conf::R), [`W`](usb_conf::W)."]
pub type USB_CONF = crate::Reg<usb_conf::USB_CONF_SPEC>;
#[doc = "usb configure"]
pub mod usb_conf;
#[doc = "configure touch controller\n\nRead-write, reset value `0x007f_ffff`. Fields: [`R`](touch_timeout_ctrl::R), [`W`](touch_timeout_ctrl::W)."]
pub type TOUCH_TIMEOUT_CTRL = crate::Reg<touch_timeout_ctrl::TOUCH_TIMEOUT_CTRL_SPEC>;
#[doc = "configure touch controller"]
pub mod touch_timeout_ctrl;
#[doc = "get reject casue\n\nRead-only, reset value `0`. Fields: [`R`](slp_reject_cause::R)."]
pub type SLP_REJECT_CAUSE = crate::Reg<slp_reject_cause::SLP_REJECT_CAUSE_SPEC>;
#[doc = "get reject casue"]
pub mod slp_reject_cause;
#[doc = "rtc common configure\n\nRead-write, reset value `0`. Fields: [`R`](option1::R), [`W`](option1::W)."]
pub type OPTION1 = crate::Reg<option1::OPTION1_SPEC>;
#[doc = "rtc common configure"]
pub mod option1;
#[doc = "get wakeup cause\n\nRead-only, reset value `0`. Fields: [`R`](slp_wakeup_cause::R)."]
pub type SLP_WAKEUP_CAUSE = crate::Reg<slp_wakeup_cause::SLP_WAKEUP_CAUSE_SPEC>;
#[doc = "get wakeup cause"]
pub mod slp_wakeup_cause;
#[doc = "configure ulp sleep time\n\nRead-write, reset value `0xc800`. Fields: [`R`](ulp_cp_timer_1::R), [`W`](ulp_cp_timer_1::W)."]
pub type ULP_CP_TIMER_1 = crate::Reg<ulp_cp_timer_1::ULP_CP_TIMER_1_SPEC>;
#[doc = "configure ulp sleep time"]
pub mod ulp_cp_timer_1;
#[doc = "oneset rtc interrupt\n\nWrite-only, reset value `0`. Fields: [`W`](int_ena_rtc_w1ts::W)."]
pub type INT_ENA_RTC_W1TS = crate::Reg<int_ena_rtc_w1ts::INT_ENA_RTC_W1TS_SPEC>;
#[doc = "oneset rtc interrupt"]
pub mod int_ena_rtc_w1ts;
#[doc = "oneset clr rtc interrupt enable\n\nWrite-only, reset value `0`. Fields: [`W`](int_ena_rtc_w1tc::W)."]
pub type INT_ENA_RTC_W1TC = crate::Reg<int_ena_rtc_w1tc::INT_ENA_RTC_W1TC_SPEC>;
#[doc = "oneset clr rtc interrupt enable"]
pub mod int_ena_rtc_w1tc;
#[doc = "configure retention\n\nRead-write, reset value `0x2834_0000`. Fields: [`R`](retention_ctrl::R), [`W`](retention_ctrl::W)."]
pub type RETENTION_CTRL = crate::Reg<retention_ctrl::RETENTION_CTRL_SPEC>;
#[doc = "configure retention"]
pub mod retention_ctrl;
#[doc = "configure power glitch\n\nRead-write, reset value `0`. Fields: [`R`](pg_ctrl::R), [`W`](pg_ctrl::W)."]
pub type PG_CTRL = crate::Reg<pg_ctrl::PG_CTRL_SPEC>;
#[doc = "configure power glitch"]
pub mod pg_ctrl;
#[doc = "No public\n\nRead-write, reset value `0x07`. Fields: [`R`](fib_sel::R), [`W`](fib_sel::W)."]
pub type FIB_SEL = crate::Reg<fib_sel::FIB_SEL_SPEC>;
#[doc = "No public"]
pub mod fib_sel;
#[doc = "configure touch dac\n\nRead-write, reset value `0`. Fields: [`R`](touch_dac::R), [`W`](touch_dac::W)."]
pub type TOUCH_DAC = crate::Reg<touch_dac::TOUCH_DAC_SPEC>;
#[doc = "configure touch dac"]
pub mod touch_dac;
#[doc = "configure touch dac\n\nRead-write, reset value `0`. Fields: [`R`](touch_dac1::R), [`W`](touch_dac1::W)."]
pub type TOUCH_DAC1 = crate::Reg<touch_dac1::TOUCH_DAC1_SPEC>;
#[doc = "configure touch dac"]
pub mod touch_dac1;
#[doc = "configure ulp diable\n\nRead-write, reset value `0`. Fields: [`R`](cocpu_disable::R), [`W`](cocpu_disable::W)."]
pub type COCPU_DISABLE = crate::Reg<cocpu_disable::COCPU_DISABLE_SPEC>;
#[doc = "configure ulp diable"]
pub mod cocpu_disable;
#[doc = "version register\n\nRead-write, reset value `0x0210_1271`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "version register"]
pub mod date;
