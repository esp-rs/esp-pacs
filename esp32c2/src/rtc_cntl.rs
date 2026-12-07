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
    #[doc = "0x00 - register description"]
    #[inline(always)]
    pub const fn options0(self) -> OPTIONS0 {
        unsafe { <OPTIONS0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - register description"]
    #[inline(always)]
    pub const fn slp_timer0(self) -> SLP_TIMER0 {
        unsafe { <SLP_TIMER0>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - register description"]
    #[inline(always)]
    pub const fn slp_timer1(self) -> SLP_TIMER1 {
        unsafe { <SLP_TIMER1>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - register description"]
    #[inline(always)]
    pub const fn time_update(self) -> TIME_UPDATE {
        unsafe { <TIME_UPDATE>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - register description"]
    #[inline(always)]
    pub const fn time_low0(self) -> TIME_LOW0 {
        unsafe { <TIME_LOW0>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - register description"]
    #[inline(always)]
    pub const fn time_high0(self) -> TIME_HIGH0 {
        unsafe { <TIME_HIGH0>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - register description"]
    #[inline(always)]
    pub const fn state0(self) -> STATE0 {
        unsafe { <STATE0>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - register description"]
    #[inline(always)]
    pub const fn timer1(self) -> TIMER1 {
        unsafe { <TIMER1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - register description"]
    #[inline(always)]
    pub const fn timer2(self) -> TIMER2 {
        unsafe { <TIMER2>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - register description"]
    #[inline(always)]
    pub const fn timer4(self) -> TIMER4 {
        unsafe { <TIMER4>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - register description"]
    #[inline(always)]
    pub const fn timer5(self) -> TIMER5 {
        unsafe { <TIMER5>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - register description"]
    #[inline(always)]
    pub const fn ana_conf(self) -> ANA_CONF {
        unsafe { <ANA_CONF>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - register description"]
    #[inline(always)]
    pub const fn reset_state(self) -> RESET_STATE {
        unsafe { <RESET_STATE>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - register description"]
    #[inline(always)]
    pub const fn wakeup_state(self) -> WAKEUP_STATE {
        unsafe { <WAKEUP_STATE>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - register description"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - register description"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - register description"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - register description"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - register description"]
    #[inline(always)]
    pub const fn store0(self) -> STORE0 {
        unsafe { <STORE0>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - register description"]
    #[inline(always)]
    pub const fn store1(self) -> STORE1 {
        unsafe { <STORE1>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - register description"]
    #[inline(always)]
    pub const fn store2(self) -> STORE2 {
        unsafe { <STORE2>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - register description"]
    #[inline(always)]
    pub const fn store3(self) -> STORE3 {
        unsafe { <STORE3>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - register description"]
    #[inline(always)]
    pub const fn ext_xtl_conf(self) -> EXT_XTL_CONF {
        unsafe { <EXT_XTL_CONF>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - register description"]
    #[inline(always)]
    pub const fn ext_wakeup_conf(self) -> EXT_WAKEUP_CONF {
        unsafe { <EXT_WAKEUP_CONF>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - register description"]
    #[inline(always)]
    pub const fn slp_reject_conf(self) -> SLP_REJECT_CONF {
        unsafe { <SLP_REJECT_CONF>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - register description"]
    #[inline(always)]
    pub const fn cpu_period_conf(self) -> CPU_PERIOD_CONF {
        unsafe { <CPU_PERIOD_CONF>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - register description"]
    #[inline(always)]
    pub const fn clk_conf(self) -> CLK_CONF {
        unsafe { <CLK_CONF>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - register description"]
    #[inline(always)]
    pub const fn slow_clk_conf(self) -> SLOW_CLK_CONF {
        unsafe { <SLOW_CLK_CONF>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - register description"]
    #[inline(always)]
    pub const fn bias_conf(self) -> BIAS_CONF {
        unsafe { <BIAS_CONF>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - register description"]
    #[inline(always)]
    pub const fn rtc_cntl(self) -> RTC_CNTL {
        unsafe { <RTC_CNTL>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - register description"]
    #[inline(always)]
    pub const fn pwc(self) -> PWC {
        unsafe { <PWC>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - register description"]
    #[inline(always)]
    pub const fn dig_pwc(self) -> DIG_PWC {
        unsafe { <DIG_PWC>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - register description"]
    #[inline(always)]
    pub const fn dig_iso(self) -> DIG_ISO {
        unsafe { <DIG_ISO>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - register description"]
    #[inline(always)]
    pub const fn wdtconfig0(self) -> WDTCONFIG0 {
        unsafe { <WDTCONFIG0>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88..0x98 - register description"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `WDTCONFIG1` register.</div>"]
    #[inline(always)]
    pub const fn wdtconfig(self, n: usize) -> WDTCONFIG {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <WDTCONFIG>::from_ptr(self.ptr.wrapping_add(136 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x88..0x98 - register description"]
    #[inline(always)]
    pub fn wdtconfig_iter(self) -> crate::ArrayIter<WDTCONFIG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(136), 4, 4) }
    }
    #[doc = "0x98 - register description"]
    #[inline(always)]
    pub const fn wdtfeed(self) -> WDTFEED {
        unsafe { <WDTFEED>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - register description"]
    #[inline(always)]
    pub const fn wdtwprotect(self) -> WDTWPROTECT {
        unsafe { <WDTWPROTECT>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - register description"]
    #[inline(always)]
    pub const fn swd_conf(self) -> SWD_CONF {
        unsafe { <SWD_CONF>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - register description"]
    #[inline(always)]
    pub const fn swd_wprotect(self) -> SWD_WPROTECT {
        unsafe { <SWD_WPROTECT>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - register description"]
    #[inline(always)]
    pub const fn sw_cpu_stall(self) -> SW_CPU_STALL {
        unsafe { <SW_CPU_STALL>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - register description"]
    #[inline(always)]
    pub const fn store4(self) -> STORE4 {
        unsafe { <STORE4>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - register description"]
    #[inline(always)]
    pub const fn store5(self) -> STORE5 {
        unsafe { <STORE5>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - register description"]
    #[inline(always)]
    pub const fn store6(self) -> STORE6 {
        unsafe { <STORE6>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - register description"]
    #[inline(always)]
    pub const fn store7(self) -> STORE7 {
        unsafe { <STORE7>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - register description"]
    #[inline(always)]
    pub const fn low_power_st(self) -> LOW_POWER_ST {
        unsafe { <LOW_POWER_ST>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - register description"]
    #[inline(always)]
    pub const fn diag0(self) -> DIAG0 {
        unsafe { <DIAG0>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - register description"]
    #[inline(always)]
    pub const fn pad_hold(self) -> PAD_HOLD {
        unsafe { <PAD_HOLD>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - register description"]
    #[inline(always)]
    pub const fn dig_pad_hold(self) -> DIG_PAD_HOLD {
        unsafe { <DIG_PAD_HOLD>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - register description"]
    #[inline(always)]
    pub const fn brown_out(self) -> BROWN_OUT {
        unsafe { <BROWN_OUT>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - register description"]
    #[inline(always)]
    pub const fn time_low1(self) -> TIME_LOW1 {
        unsafe { <TIME_LOW1>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - register description"]
    #[inline(always)]
    pub const fn time_high1(self) -> TIME_HIGH1 {
        unsafe { <TIME_HIGH1>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - register description"]
    #[inline(always)]
    pub const fn usb_conf(self) -> USB_CONF {
        unsafe { <USB_CONF>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - register description"]
    #[inline(always)]
    pub const fn slp_reject_cause(self) -> SLP_REJECT_CAUSE {
        unsafe { <SLP_REJECT_CAUSE>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - register description"]
    #[inline(always)]
    pub const fn option1(self) -> OPTION1 {
        unsafe { <OPTION1>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - register description"]
    #[inline(always)]
    pub const fn slp_wakeup_cause(self) -> SLP_WAKEUP_CAUSE {
        unsafe { <SLP_WAKEUP_CAUSE>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - register description"]
    #[inline(always)]
    pub const fn ulp_cp_timer_1(self) -> ULP_CP_TIMER_1 {
        unsafe { <ULP_CP_TIMER_1>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - register description"]
    #[inline(always)]
    pub const fn int_ena_rtc_w1ts(self) -> INT_ENA_RTC_W1TS {
        unsafe { <INT_ENA_RTC_W1TS>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - register description"]
    #[inline(always)]
    pub const fn int_ena_rtc_w1tc(self) -> INT_ENA_RTC_W1TC {
        unsafe { <INT_ENA_RTC_W1TC>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - register description"]
    #[inline(always)]
    pub const fn cntl_retention_ctrl(self) -> CNTL_RETENTION_CTRL {
        unsafe { <CNTL_RETENTION_CTRL>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - register description"]
    #[inline(always)]
    pub const fn fib_sel(self) -> FIB_SEL {
        unsafe { <FIB_SEL>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - register description"]
    #[inline(always)]
    pub const fn cntl_gpio_wakeup(self) -> CNTL_GPIO_WAKEUP {
        unsafe { <CNTL_GPIO_WAKEUP>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - register description"]
    #[inline(always)]
    pub const fn cntl_dbg_sel(self) -> CNTL_DBG_SEL {
        unsafe { <CNTL_DBG_SEL>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - register description"]
    #[inline(always)]
    pub const fn cntl_dbg_map(self) -> CNTL_DBG_MAP {
        unsafe { <CNTL_DBG_MAP>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - register description"]
    #[inline(always)]
    pub const fn cntl_sensor_ctrl(self) -> CNTL_SENSOR_CTRL {
        unsafe { <CNTL_SENSOR_CTRL>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - register description"]
    #[inline(always)]
    pub const fn cntl_dbg_sar_sel(self) -> CNTL_DBG_SAR_SEL {
        unsafe { <CNTL_DBG_SAR_SEL>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x1fc - register description"]
    #[inline(always)]
    pub const fn cntl_date(self) -> CNTL_DATE {
        unsafe { <CNTL_DATE>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
}
#[doc = "register description\n\nRead-write, reset value `0x1000_a000`. Fields: [`R`](options0::R), [`W`](options0::W)."]
pub type OPTIONS0 = crate::Reg<options0::OPTIONS0_SPEC>;
#[doc = "register description"]
pub mod options0;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](slp_timer0::R), [`W`](slp_timer0::W)."]
pub type SLP_TIMER0 = crate::Reg<slp_timer0::SLP_TIMER0_SPEC>;
#[doc = "register description"]
pub mod slp_timer0;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](slp_timer1::R), [`W`](slp_timer1::W)."]
pub type SLP_TIMER1 = crate::Reg<slp_timer1::SLP_TIMER1_SPEC>;
#[doc = "register description"]
pub mod slp_timer1;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](time_update::R), [`W`](time_update::W)."]
pub type TIME_UPDATE = crate::Reg<time_update::TIME_UPDATE_SPEC>;
#[doc = "register description"]
pub mod time_update;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](time_low0::R), [`W`](time_low0::W)."]
pub type TIME_LOW0 = crate::Reg<time_low0::TIME_LOW0_SPEC>;
#[doc = "register description"]
pub mod time_low0;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](time_high0::R), [`W`](time_high0::W)."]
pub type TIME_HIGH0 = crate::Reg<time_high0::TIME_HIGH0_SPEC>;
#[doc = "register description"]
pub mod time_high0;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](state0::R), [`W`](state0::W)."]
pub type STATE0 = crate::Reg<state0::STATE0_SPEC>;
#[doc = "register description"]
pub mod state0;
#[doc = "register description\n\nRead-write, reset value `0x2814_0403`. Fields: [`R`](timer1::R), [`W`](timer1::W)."]
pub type TIMER1 = crate::Reg<timer1::TIMER1_SPEC>;
#[doc = "register description"]
pub mod timer1;
#[doc = "register description\n\nRead-write, reset value `0x0100_0000`. Fields: [`R`](timer2::R), [`W`](timer2::W)."]
pub type TIMER2 = crate::Reg<timer2::TIMER2_SPEC>;
#[doc = "register description"]
pub mod timer2;
#[doc = "register description\n\nRead-write, reset value `0x1020_0000`. Fields: [`R`](timer4::R), [`W`](timer4::W)."]
pub type TIMER4 = crate::Reg<timer4::TIMER4_SPEC>;
#[doc = "register description"]
pub mod timer4;
#[doc = "register description\n\nRead-write, reset value `0x8000`. Fields: [`R`](timer5::R), [`W`](timer5::W)."]
pub type TIMER5 = crate::Reg<timer5::TIMER5_SPEC>;
#[doc = "register description"]
pub mod timer5;
#[doc = "register description\n\nRead-write, reset value `0x0044_0000`. Fields: [`R`](ana_conf::R), [`W`](ana_conf::W)."]
pub type ANA_CONF = crate::Reg<ana_conf::ANA_CONF_SPEC>;
#[doc = "register description"]
pub mod ana_conf;
#[doc = "register description\n\nRead-write, reset value `0x2000`. Fields: [`R`](reset_state::R), [`W`](reset_state::W)."]
pub type RESET_STATE = crate::Reg<reset_state::RESET_STATE_SPEC>;
#[doc = "register description"]
pub mod reset_state;
#[doc = "register description\n\nRead-write, reset value `0x0006_0000`. Fields: [`R`](wakeup_state::R), [`W`](wakeup_state::W)."]
pub type WAKEUP_STATE = crate::Reg<wakeup_state::WAKEUP_STATE_SPEC>;
#[doc = "register description"]
pub mod wakeup_state;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "register description"]
pub mod int_ena;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "register description"]
pub mod int_raw;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](int_st::R), [`W`](int_st::W)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "register description"]
pub mod int_st;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](int_clr::R), [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "register description"]
pub mod int_clr;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](store0::R), [`W`](store0::W)."]
pub type STORE0 = crate::Reg<store0::STORE0_SPEC>;
#[doc = "register description"]
pub mod store0;
pub use store0 as store1;
pub use store0 as store2;
pub use store0 as store3;
pub use STORE0 as STORE1;
pub use STORE0 as STORE2;
pub use STORE0 as STORE3;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](ext_xtl_conf::R), [`W`](ext_xtl_conf::W)."]
pub type EXT_XTL_CONF = crate::Reg<ext_xtl_conf::EXT_XTL_CONF_SPEC>;
#[doc = "register description"]
pub mod ext_xtl_conf;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](ext_wakeup_conf::R), [`W`](ext_wakeup_conf::W)."]
pub type EXT_WAKEUP_CONF = crate::Reg<ext_wakeup_conf::EXT_WAKEUP_CONF_SPEC>;
#[doc = "register description"]
pub mod ext_wakeup_conf;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](slp_reject_conf::R), [`W`](slp_reject_conf::W)."]
pub type SLP_REJECT_CONF = crate::Reg<slp_reject_conf::SLP_REJECT_CONF_SPEC>;
#[doc = "register description"]
pub mod slp_reject_conf;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](cpu_period_conf::R), [`W`](cpu_period_conf::W)."]
pub type CPU_PERIOD_CONF = crate::Reg<cpu_period_conf::CPU_PERIOD_CONF_SPEC>;
#[doc = "register description"]
pub mod cpu_period_conf;
#[doc = "register description\n\nRead-write, reset value `0x1158_3218`. Fields: [`R`](clk_conf::R), [`W`](clk_conf::W)."]
pub type CLK_CONF = crate::Reg<clk_conf::CLK_CONF_SPEC>;
#[doc = "register description"]
pub mod clk_conf;
#[doc = "register description\n\nRead-write, reset value `0x0040_0000`. Fields: [`R`](slow_clk_conf::R), [`W`](slow_clk_conf::W)."]
pub type SLOW_CLK_CONF = crate::Reg<slow_clk_conf::SLOW_CLK_CONF_SPEC>;
#[doc = "register description"]
pub mod slow_clk_conf;
#[doc = "register description\n\nRead-write, reset value `0x0001_0800`. Fields: [`R`](bias_conf::R), [`W`](bias_conf::W)."]
pub type BIAS_CONF = crate::Reg<bias_conf::BIAS_CONF_SPEC>;
#[doc = "register description"]
pub mod bias_conf;
#[doc = "register description\n\nRead-write, reset value `0x8000_0000`. Fields: [`R`](rtc_cntl::R), [`W`](rtc_cntl::W)."]
pub type RTC_CNTL = crate::Reg<rtc_cntl::RTC_CNTL_SPEC>;
#[doc = "register description"]
pub mod rtc_cntl;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](pwc::R), [`W`](pwc::W)."]
pub type PWC = crate::Reg<pwc::PWC_SPEC>;
#[doc = "register description"]
pub mod pwc;
#[doc = "register description\n\nRead-write, reset value `0x0010_0020`. Fields: [`R`](dig_pwc::R), [`W`](dig_pwc::W)."]
pub type DIG_PWC = crate::Reg<dig_pwc::DIG_PWC_SPEC>;
#[doc = "register description"]
pub mod dig_pwc;
#[doc = "register description\n\nRead-write, reset value `0x8000_5080`. Fields: [`R`](dig_iso::R), [`W`](dig_iso::W)."]
pub type DIG_ISO = crate::Reg<dig_iso::DIG_ISO_SPEC>;
#[doc = "register description"]
pub mod dig_iso;
#[doc = "register description\n\nRead-write, reset value `0x0001_3214`. Fields: [`R`](wdtconfig0::R), [`W`](wdtconfig0::W)."]
pub type WDTCONFIG0 = crate::Reg<wdtconfig0::WDTCONFIG0_SPEC>;
#[doc = "register description"]
pub mod wdtconfig0;
#[doc = "register description\n\nRead-write, reset value `0x0003_0d40`. Fields: [`R`](wdtconfig::R), [`W`](wdtconfig::W)."]
pub type WDTCONFIG = crate::Reg<wdtconfig::WDTCONFIG_SPEC>;
#[doc = "register description"]
pub mod wdtconfig;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](wdtfeed::R), [`W`](wdtfeed::W)."]
pub type WDTFEED = crate::Reg<wdtfeed::WDTFEED_SPEC>;
#[doc = "register description"]
pub mod wdtfeed;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](wdtwprotect::R), [`W`](wdtwprotect::W)."]
pub type WDTWPROTECT = crate::Reg<wdtwprotect::WDTWPROTECT_SPEC>;
#[doc = "register description"]
pub mod wdtwprotect;
#[doc = "register description\n\nRead-write, reset value `0x04b0_0000`. Fields: [`R`](swd_conf::R), [`W`](swd_conf::W)."]
pub type SWD_CONF = crate::Reg<swd_conf::SWD_CONF_SPEC>;
#[doc = "register description"]
pub mod swd_conf;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](swd_wprotect::R), [`W`](swd_wprotect::W)."]
pub type SWD_WPROTECT = crate::Reg<swd_wprotect::SWD_WPROTECT_SPEC>;
#[doc = "register description"]
pub mod swd_wprotect;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](sw_cpu_stall::R), [`W`](sw_cpu_stall::W)."]
pub type SW_CPU_STALL = crate::Reg<sw_cpu_stall::SW_CPU_STALL_SPEC>;
#[doc = "register description"]
pub mod sw_cpu_stall;
pub use store0 as store4;
pub use store0 as store5;
pub use store0 as store6;
pub use store0 as store7;
pub use STORE0 as STORE4;
pub use STORE0 as STORE5;
pub use STORE0 as STORE6;
pub use STORE0 as STORE7;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](low_power_st::R), [`W`](low_power_st::W)."]
pub type LOW_POWER_ST = crate::Reg<low_power_st::LOW_POWER_ST_SPEC>;
#[doc = "register description"]
pub mod low_power_st;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](diag0::R), [`W`](diag0::W)."]
pub type DIAG0 = crate::Reg<diag0::DIAG0_SPEC>;
#[doc = "register description"]
pub mod diag0;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](pad_hold::R), [`W`](pad_hold::W)."]
pub type PAD_HOLD = crate::Reg<pad_hold::PAD_HOLD_SPEC>;
#[doc = "register description"]
pub mod pad_hold;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](dig_pad_hold::R), [`W`](dig_pad_hold::W)."]
pub type DIG_PAD_HOLD = crate::Reg<dig_pad_hold::DIG_PAD_HOLD_SPEC>;
#[doc = "register description"]
pub mod dig_pad_hold;
#[doc = "register description\n\nRead-write, reset value `0x43ff_0010`. Fields: [`R`](brown_out::R), [`W`](brown_out::W)."]
pub type BROWN_OUT = crate::Reg<brown_out::BROWN_OUT_SPEC>;
#[doc = "register description"]
pub mod brown_out;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](time_low1::R), [`W`](time_low1::W)."]
pub type TIME_LOW1 = crate::Reg<time_low1::TIME_LOW1_SPEC>;
#[doc = "register description"]
pub mod time_low1;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](time_high1::R), [`W`](time_high1::W)."]
pub type TIME_HIGH1 = crate::Reg<time_high1::TIME_HIGH1_SPEC>;
#[doc = "register description"]
pub mod time_high1;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](usb_conf::R), [`W`](usb_conf::W)."]
pub type USB_CONF = crate::Reg<usb_conf::USB_CONF_SPEC>;
#[doc = "register description"]
pub mod usb_conf;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](slp_reject_cause::R), [`W`](slp_reject_cause::W)."]
pub type SLP_REJECT_CAUSE = crate::Reg<slp_reject_cause::SLP_REJECT_CAUSE_SPEC>;
#[doc = "register description"]
pub mod slp_reject_cause;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](option1::R), [`W`](option1::W)."]
pub type OPTION1 = crate::Reg<option1::OPTION1_SPEC>;
#[doc = "register description"]
pub mod option1;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](slp_wakeup_cause::R), [`W`](slp_wakeup_cause::W)."]
pub type SLP_WAKEUP_CAUSE = crate::Reg<slp_wakeup_cause::SLP_WAKEUP_CAUSE_SPEC>;
#[doc = "register description"]
pub mod slp_wakeup_cause;
#[doc = "register description\n\nRead-write, reset value `0xc800`. Fields: [`R`](ulp_cp_timer_1::R), [`W`](ulp_cp_timer_1::W)."]
pub type ULP_CP_TIMER_1 = crate::Reg<ulp_cp_timer_1::ULP_CP_TIMER_1_SPEC>;
#[doc = "register description"]
pub mod ulp_cp_timer_1;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](int_ena_rtc_w1ts::R), [`W`](int_ena_rtc_w1ts::W)."]
pub type INT_ENA_RTC_W1TS = crate::Reg<int_ena_rtc_w1ts::INT_ENA_RTC_W1TS_SPEC>;
#[doc = "register description"]
pub mod int_ena_rtc_w1ts;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](int_ena_rtc_w1tc::R), [`W`](int_ena_rtc_w1tc::W)."]
pub type INT_ENA_RTC_W1TC = crate::Reg<int_ena_rtc_w1tc::INT_ENA_RTC_W1TC_SPEC>;
#[doc = "register description"]
pub mod int_ena_rtc_w1tc;
#[doc = "register description\n\nRead-write, reset value `0xa0d0_0000`. Fields: [`R`](cntl_retention_ctrl::R), [`W`](cntl_retention_ctrl::W)."]
pub type CNTL_RETENTION_CTRL = crate::Reg<cntl_retention_ctrl::CNTL_RETENTION_CTRL_SPEC>;
#[doc = "register description"]
pub mod cntl_retention_ctrl;
#[doc = "register description\n\nRead-write, reset value `0x07`. Fields: [`R`](fib_sel::R), [`W`](fib_sel::W)."]
pub type FIB_SEL = crate::Reg<fib_sel::FIB_SEL_SPEC>;
#[doc = "register description"]
pub mod fib_sel;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](cntl_gpio_wakeup::R), [`W`](cntl_gpio_wakeup::W)."]
pub type CNTL_GPIO_WAKEUP = crate::Reg<cntl_gpio_wakeup::CNTL_GPIO_WAKEUP_SPEC>;
#[doc = "register description"]
pub mod cntl_gpio_wakeup;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](cntl_dbg_sel::R), [`W`](cntl_dbg_sel::W)."]
pub type CNTL_DBG_SEL = crate::Reg<cntl_dbg_sel::CNTL_DBG_SEL_SPEC>;
#[doc = "register description"]
pub mod cntl_dbg_sel;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](cntl_dbg_map::R), [`W`](cntl_dbg_map::W)."]
pub type CNTL_DBG_MAP = crate::Reg<cntl_dbg_map::CNTL_DBG_MAP_SPEC>;
#[doc = "register description"]
pub mod cntl_dbg_map;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](cntl_sensor_ctrl::R), [`W`](cntl_sensor_ctrl::W)."]
pub type CNTL_SENSOR_CTRL = crate::Reg<cntl_sensor_ctrl::CNTL_SENSOR_CTRL_SPEC>;
#[doc = "register description"]
pub mod cntl_sensor_ctrl;
#[doc = "register description\n\nRead-write, reset value `0`. Fields: [`R`](cntl_dbg_sar_sel::R), [`W`](cntl_dbg_sar_sel::W)."]
pub type CNTL_DBG_SAR_SEL = crate::Reg<cntl_dbg_sar_sel::CNTL_DBG_SAR_SEL_SPEC>;
#[doc = "register description"]
pub mod cntl_dbg_sar_sel;
pub use crate::apb_ctrl::{date as cntl_date, DATE as CNTL_DATE};
