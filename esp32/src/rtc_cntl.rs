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
    #[doc = "0x00 - "]
    #[inline(always)]
    pub const fn options0(self) -> OPTIONS0 {
        unsafe { <OPTIONS0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - "]
    #[inline(always)]
    pub const fn slp_timer0(self) -> SLP_TIMER0 {
        unsafe { <SLP_TIMER0>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - "]
    #[inline(always)]
    pub const fn slp_timer1(self) -> SLP_TIMER1 {
        unsafe { <SLP_TIMER1>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - "]
    #[inline(always)]
    pub const fn time_update(self) -> TIME_UPDATE {
        unsafe { <TIME_UPDATE>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - "]
    #[inline(always)]
    pub const fn time0(self) -> TIME0 {
        unsafe { <TIME0>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - "]
    #[inline(always)]
    pub const fn time1(self) -> TIME1 {
        unsafe { <TIME1>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - "]
    #[inline(always)]
    pub const fn state0(self) -> STATE0 {
        unsafe { <STATE0>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - "]
    #[inline(always)]
    pub const fn timer1(self) -> TIMER1 {
        unsafe { <TIMER1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - "]
    #[inline(always)]
    pub const fn timer2(self) -> TIMER2 {
        unsafe { <TIMER2>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - "]
    #[inline(always)]
    pub const fn timer3(self) -> TIMER3 {
        unsafe { <TIMER3>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - "]
    #[inline(always)]
    pub const fn timer4(self) -> TIMER4 {
        unsafe { <TIMER4>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - "]
    #[inline(always)]
    pub const fn timer5(self) -> TIMER5 {
        unsafe { <TIMER5>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - "]
    #[inline(always)]
    pub const fn ana_conf(self) -> ANA_CONF {
        unsafe { <ANA_CONF>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - "]
    #[inline(always)]
    pub const fn reset_state(self) -> RESET_STATE {
        unsafe { <RESET_STATE>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - "]
    #[inline(always)]
    pub const fn wakeup_state(self) -> WAKEUP_STATE {
        unsafe { <WAKEUP_STATE>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - "]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - "]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - "]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - "]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - "]
    #[inline(always)]
    pub const fn store0(self) -> STORE0 {
        unsafe { <STORE0>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - "]
    #[inline(always)]
    pub const fn store1(self) -> STORE1 {
        unsafe { <STORE1>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - "]
    #[inline(always)]
    pub const fn store2(self) -> STORE2 {
        unsafe { <STORE2>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - "]
    #[inline(always)]
    pub const fn store3(self) -> STORE3 {
        unsafe { <STORE3>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - "]
    #[inline(always)]
    pub const fn ext_xtl_conf(self) -> EXT_XTL_CONF {
        unsafe { <EXT_XTL_CONF>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - "]
    #[inline(always)]
    pub const fn ext_wakeup_conf(self) -> EXT_WAKEUP_CONF {
        unsafe { <EXT_WAKEUP_CONF>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - "]
    #[inline(always)]
    pub const fn slp_reject_conf(self) -> SLP_REJECT_CONF {
        unsafe { <SLP_REJECT_CONF>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - "]
    #[inline(always)]
    pub const fn cpu_period_conf(self) -> CPU_PERIOD_CONF {
        unsafe { <CPU_PERIOD_CONF>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - "]
    #[inline(always)]
    pub const fn sdio_act_conf(self) -> SDIO_ACT_CONF {
        unsafe { <SDIO_ACT_CONF>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - "]
    #[inline(always)]
    pub const fn clk_conf(self) -> CLK_CONF {
        unsafe { <CLK_CONF>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - "]
    #[inline(always)]
    pub const fn sdio_conf(self) -> SDIO_CONF {
        unsafe { <SDIO_CONF>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - "]
    #[inline(always)]
    pub const fn bias_conf(self) -> BIAS_CONF {
        unsafe { <BIAS_CONF>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - "]
    #[inline(always)]
    pub const fn reg(self) -> REG {
        unsafe { <REG>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - "]
    #[inline(always)]
    pub const fn pwc(self) -> PWC {
        unsafe { <PWC>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - "]
    #[inline(always)]
    pub const fn dig_pwc(self) -> DIG_PWC {
        unsafe { <DIG_PWC>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - "]
    #[inline(always)]
    pub const fn dig_iso(self) -> DIG_ISO {
        unsafe { <DIG_ISO>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - "]
    #[inline(always)]
    pub const fn wdtconfig0(self) -> WDTCONFIG0 {
        unsafe { <WDTCONFIG0>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90..0xa0 - "]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `WDTCONFIG1` register.</div>"]
    #[inline(always)]
    pub const fn wdtconfig(self, n: usize) -> WDTCONFIG {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <WDTCONFIG>::from_ptr(self.ptr.wrapping_add(144 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x90..0xa0 - "]
    #[inline(always)]
    pub fn wdtconfig_iter(self) -> crate::ArrayIter<WDTCONFIG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(144), 4, 4) }
    }
    #[doc = "0xa0 - "]
    #[inline(always)]
    pub const fn wdtfeed(self) -> WDTFEED {
        unsafe { <WDTFEED>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - "]
    #[inline(always)]
    pub const fn wdtwprotect(self) -> WDTWPROTECT {
        unsafe { <WDTWPROTECT>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - "]
    #[inline(always)]
    pub const fn test_mux(self) -> TEST_MUX {
        unsafe { <TEST_MUX>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - "]
    #[inline(always)]
    pub const fn sw_cpu_stall(self) -> SW_CPU_STALL {
        unsafe { <SW_CPU_STALL>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - "]
    #[inline(always)]
    pub const fn store4(self) -> STORE4 {
        unsafe { <STORE4>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - "]
    #[inline(always)]
    pub const fn store5(self) -> STORE5 {
        unsafe { <STORE5>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - "]
    #[inline(always)]
    pub const fn store6(self) -> STORE6 {
        unsafe { <STORE6>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - "]
    #[inline(always)]
    pub const fn store7(self) -> STORE7 {
        unsafe { <STORE7>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - "]
    #[inline(always)]
    pub const fn low_power_st(self) -> LOW_POWER_ST {
        unsafe { <LOW_POWER_ST>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - "]
    #[inline(always)]
    pub const fn diag1(self) -> DIAG1 {
        unsafe { <DIAG1>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - "]
    #[inline(always)]
    pub const fn hold_force(self) -> HOLD_FORCE {
        unsafe { <HOLD_FORCE>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - "]
    #[inline(always)]
    pub const fn ext_wakeup1(self) -> EXT_WAKEUP1 {
        unsafe { <EXT_WAKEUP1>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - "]
    #[inline(always)]
    pub const fn ext_wakeup1_status(self) -> EXT_WAKEUP1_STATUS {
        unsafe { <EXT_WAKEUP1_STATUS>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - "]
    #[inline(always)]
    pub const fn brown_out(self) -> BROWN_OUT {
        unsafe { <BROWN_OUT>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0x13c - "]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(316).cast()) }
    }
}
#[doc = "Read-write, reset value `0x1c49_2000`. Fields: [`R`](options0::R), [`W`](options0::W)."]
pub type OPTIONS0 = crate::Reg<options0::OPTIONS0_SPEC>;
#[doc = ""]
pub mod options0;
#[doc = "Read-write, reset value `0`. Fields: [`R`](slp_timer0::R), [`W`](slp_timer0::W)."]
pub type SLP_TIMER0 = crate::Reg<slp_timer0::SLP_TIMER0_SPEC>;
#[doc = ""]
pub mod slp_timer0;
#[doc = "Read-write, reset value `0`. Fields: [`R`](slp_timer1::R), [`W`](slp_timer1::W)."]
pub type SLP_TIMER1 = crate::Reg<slp_timer1::SLP_TIMER1_SPEC>;
#[doc = ""]
pub mod slp_timer1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](time_update::R), [`W`](time_update::W)."]
pub type TIME_UPDATE = crate::Reg<time_update::TIME_UPDATE_SPEC>;
#[doc = ""]
pub mod time_update;
#[doc = "Read-only, reset value `0`. Fields: [`R`](time0::R)."]
pub type TIME0 = crate::Reg<time0::TIME0_SPEC>;
#[doc = ""]
pub mod time0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](time1::R)."]
pub type TIME1 = crate::Reg<time1::TIME1_SPEC>;
#[doc = ""]
pub mod time1;
#[doc = "Read-write, reset value `0x0030_0000`. Fields: [`R`](state0::R), [`W`](state0::W)."]
pub type STATE0 = crate::Reg<state0::STATE0_SPEC>;
#[doc = ""]
pub mod state0;
#[doc = "Read-write, reset value `0x2814_0403`. Fields: [`R`](timer1::R), [`W`](timer1::W)."]
pub type TIMER1 = crate::Reg<timer1::TIMER1_SPEC>;
#[doc = ""]
pub mod timer1;
#[doc = "Read-write, reset value `0x0108_0000`. Fields: [`R`](timer2::R), [`W`](timer2::W)."]
pub type TIMER2 = crate::Reg<timer2::TIMER2_SPEC>;
#[doc = ""]
pub mod timer2;
#[doc = "Read-write, reset value `0x1416_0a08`. Fields: [`R`](timer3::R), [`W`](timer3::W)."]
pub type TIMER3 = crate::Reg<timer3::TIMER3_SPEC>;
#[doc = ""]
pub mod timer3;
#[doc = "Read-write, reset value `0x1020_0a08`. Fields: [`R`](timer4::R), [`W`](timer4::W)."]
pub type TIMER4 = crate::Reg<timer4::TIMER4_SPEC>;
#[doc = ""]
pub mod timer4;
#[doc = "Read-write, reset value `0x1214_8001`. Fields: [`R`](timer5::R), [`W`](timer5::W)."]
pub type TIMER5 = crate::Reg<timer5::TIMER5_SPEC>;
#[doc = ""]
pub mod timer5;
#[doc = "Read-write, reset value `0x0080_0000`. Fields: [`R`](ana_conf::R), [`W`](ana_conf::W)."]
pub type ANA_CONF = crate::Reg<ana_conf::ANA_CONF_SPEC>;
#[doc = ""]
pub mod ana_conf;
#[doc = "Read-write, reset value `0x3000`. Fields: [`R`](reset_state::R), [`W`](reset_state::W)."]
pub type RESET_STATE = crate::Reg<reset_state::RESET_STATE_SPEC>;
#[doc = ""]
pub mod reset_state;
#[doc = "Read-write, reset value `0x6000`. Fields: [`R`](wakeup_state::R), [`W`](wakeup_state::W)."]
pub type WAKEUP_STATE = crate::Reg<wakeup_state::WAKEUP_STATE_SPEC>;
#[doc = ""]
pub mod wakeup_state;
#[doc = "Read-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = ""]
pub mod int_ena;
#[doc = "Read-only, reset value `0`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = ""]
pub mod int_raw;
#[doc = "Read-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = ""]
pub mod int_st;
#[doc = "Write-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = ""]
pub mod int_clr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](store0::R), [`W`](store0::W)."]
pub type STORE0 = crate::Reg<store0::STORE0_SPEC>;
#[doc = ""]
pub mod store0;
pub use store0 as store1;
pub use store0 as store2;
pub use store0 as store3;
pub use STORE0 as STORE1;
pub use STORE0 as STORE2;
pub use STORE0 as STORE3;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ext_xtl_conf::R), [`W`](ext_xtl_conf::W)."]
pub type EXT_XTL_CONF = crate::Reg<ext_xtl_conf::EXT_XTL_CONF_SPEC>;
#[doc = ""]
pub mod ext_xtl_conf;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ext_wakeup_conf::R), [`W`](ext_wakeup_conf::W)."]
pub type EXT_WAKEUP_CONF = crate::Reg<ext_wakeup_conf::EXT_WAKEUP_CONF_SPEC>;
#[doc = ""]
pub mod ext_wakeup_conf;
#[doc = "Read-write, reset value `0`. Fields: [`R`](slp_reject_conf::R), [`W`](slp_reject_conf::W)."]
pub type SLP_REJECT_CONF = crate::Reg<slp_reject_conf::SLP_REJECT_CONF_SPEC>;
#[doc = ""]
pub mod slp_reject_conf;
#[doc = "Read-write, reset value `0`. Fields: [`R`](cpu_period_conf::R), [`W`](cpu_period_conf::W)."]
pub type CPU_PERIOD_CONF = crate::Reg<cpu_period_conf::CPU_PERIOD_CONF_SPEC>;
#[doc = ""]
pub mod cpu_period_conf;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sdio_act_conf::R), [`W`](sdio_act_conf::W)."]
pub type SDIO_ACT_CONF = crate::Reg<sdio_act_conf::SDIO_ACT_CONF_SPEC>;
#[doc = ""]
pub mod sdio_act_conf;
#[doc = "Read-write, reset value `0x2210`. Fields: [`R`](clk_conf::R), [`W`](clk_conf::W)."]
pub type CLK_CONF = crate::Reg<clk_conf::CLK_CONF_SPEC>;
#[doc = ""]
pub mod clk_conf;
#[doc = "Read-write, reset value `0x02a0_0000`. Fields: [`R`](sdio_conf::R), [`W`](sdio_conf::W)."]
pub type SDIO_CONF = crate::Reg<sdio_conf::SDIO_CONF_SPEC>;
#[doc = ""]
pub mod sdio_conf;
#[doc = "Read-write, reset value `0`. Fields: [`R`](bias_conf::R), [`W`](bias_conf::W)."]
pub type BIAS_CONF = crate::Reg<bias_conf::BIAS_CONF_SPEC>;
#[doc = ""]
pub mod bias_conf;
#[doc = "Read-write, reset value `0x2900_2400`. Fields: [`R`](reg::R), [`W`](reg::W)."]
pub type REG = crate::Reg<reg::REG_SPEC>;
#[doc = ""]
pub mod reg;
#[doc = "Read-write, reset value `0x0001_2925`. Fields: [`R`](pwc::R), [`W`](pwc::W)."]
pub type PWC = crate::Reg<pwc::PWC_SPEC>;
#[doc = ""]
pub mod pwc;
#[doc = "Read-write, reset value `0x0015_5550`. Fields: [`R`](dig_pwc::R), [`W`](dig_pwc::W)."]
pub type DIG_PWC = crate::Reg<dig_pwc::DIG_PWC_SPEC>;
#[doc = ""]
pub mod dig_pwc;
#[doc = "Read-write, reset value `0xaaaa_5000`. Fields: [`R`](dig_iso::R), [`W`](dig_iso::W)."]
pub type DIG_ISO = crate::Reg<dig_iso::DIG_ISO_SPEC>;
#[doc = ""]
pub mod dig_iso;
#[doc = "Read-write, reset value `0x4c80`. Fields: [`R`](wdtconfig0::R), [`W`](wdtconfig0::W)."]
pub type WDTCONFIG0 = crate::Reg<wdtconfig0::WDTCONFIG0_SPEC>;
#[doc = ""]
pub mod wdtconfig0;
#[doc = "Read-write, reset value `0x0001_f400`. Fields: [`R`](wdtconfig::R), [`W`](wdtconfig::W)."]
pub type WDTCONFIG = crate::Reg<wdtconfig::WDTCONFIG_SPEC>;
#[doc = ""]
pub mod wdtconfig;
#[doc = "Write-only, reset value `0`. Fields: [`W`](wdtfeed::W)."]
pub type WDTFEED = crate::Reg<wdtfeed::WDTFEED_SPEC>;
#[doc = ""]
pub mod wdtfeed;
#[doc = "Read-write, reset value `0x50d8_3aa1`. Fields: [`R`](wdtwprotect::R), [`W`](wdtwprotect::W)."]
pub type WDTWPROTECT = crate::Reg<wdtwprotect::WDTWPROTECT_SPEC>;
#[doc = ""]
pub mod wdtwprotect;
#[doc = "Read-write, reset value `0`. Fields: [`R`](test_mux::R), [`W`](test_mux::W)."]
pub type TEST_MUX = crate::Reg<test_mux::TEST_MUX_SPEC>;
#[doc = ""]
pub mod test_mux;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sw_cpu_stall::R), [`W`](sw_cpu_stall::W)."]
pub type SW_CPU_STALL = crate::Reg<sw_cpu_stall::SW_CPU_STALL_SPEC>;
#[doc = ""]
pub mod sw_cpu_stall;
pub use store0 as store4;
pub use store0 as store5;
pub use store0 as store6;
pub use store0 as store7;
pub use STORE0 as STORE4;
pub use STORE0 as STORE5;
pub use STORE0 as STORE6;
pub use STORE0 as STORE7;
#[doc = "Read-only, reset value `0`. Fields: [`R`](low_power_st::R)."]
pub type LOW_POWER_ST = crate::Reg<low_power_st::LOW_POWER_ST_SPEC>;
#[doc = ""]
pub mod low_power_st;
#[doc = "Read-only, reset value `0`. Fields: [`R`](diag1::R)."]
pub type DIAG1 = crate::Reg<diag1::DIAG1_SPEC>;
#[doc = ""]
pub mod diag1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](hold_force::R), [`W`](hold_force::W)."]
pub type HOLD_FORCE = crate::Reg<hold_force::HOLD_FORCE_SPEC>;
#[doc = ""]
pub mod hold_force;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ext_wakeup1::R), [`W`](ext_wakeup1::W)."]
pub type EXT_WAKEUP1 = crate::Reg<ext_wakeup1::EXT_WAKEUP1_SPEC>;
#[doc = ""]
pub mod ext_wakeup1;
#[doc = "Read-only, reset value `0`. Fields: [`R`](ext_wakeup1_status::R)."]
pub type EXT_WAKEUP1_STATUS = crate::Reg<ext_wakeup1_status::EXT_WAKEUP1_STATUS_SPEC>;
#[doc = ""]
pub mod ext_wakeup1_status;
#[doc = "Read-write, reset value `0x13ff_0000`. Fields: [`R`](brown_out::R), [`W`](brown_out::W)."]
pub type BROWN_OUT = crate::Reg<brown_out::BROWN_OUT_SPEC>;
#[doc = ""]
pub mod brown_out;
pub use crate::apb_ctrl::{date, DATE};
