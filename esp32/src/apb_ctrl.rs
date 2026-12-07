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
    pub const fn sysclk_conf(self) -> SYSCLK_CONF {
        unsafe { <SYSCLK_CONF>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - "]
    #[inline(always)]
    pub const fn xtal_tick_conf(self) -> XTAL_TICK_CONF {
        unsafe { <XTAL_TICK_CONF>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - "]
    #[inline(always)]
    pub const fn pll_tick_conf(self) -> PLL_TICK_CONF {
        unsafe { <PLL_TICK_CONF>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - "]
    #[inline(always)]
    pub const fn ck8m_tick_conf(self) -> CK8M_TICK_CONF {
        unsafe { <CK8M_TICK_CONF>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - "]
    #[inline(always)]
    pub const fn apb_saradc_ctrl(self) -> APB_SARADC_CTRL {
        unsafe { <APB_SARADC_CTRL>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - "]
    #[inline(always)]
    pub const fn apb_saradc_ctrl2(self) -> APB_SARADC_CTRL2 {
        unsafe { <APB_SARADC_CTRL2>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - "]
    #[inline(always)]
    pub const fn apb_saradc_fsm(self) -> APB_SARADC_FSM {
        unsafe { <APB_SARADC_FSM>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c..0x2c - "]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `APB_SARADC_SAR1_PATT_TAB1` register.</div>"]
    #[inline(always)]
    pub const fn apb_saradc_sar1_patt_tab(self, n: usize) -> APB_SARADC_SAR1_PATT_TAB {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <APB_SARADC_SAR1_PATT_TAB>::from_ptr(self.ptr.wrapping_add(28 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1c..0x2c - "]
    #[inline(always)]
    pub fn apb_saradc_sar1_patt_tab_iter(self) -> crate::ArrayIter<APB_SARADC_SAR1_PATT_TAB> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(28), 4, 4) }
    }
    #[doc = "0x2c..0x3c - "]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `APB_SARADC_SAR2_PATT_TAB1` register.</div>"]
    #[inline(always)]
    pub const fn apb_saradc_sar2_patt_tab(self, n: usize) -> APB_SARADC_SAR2_PATT_TAB {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <APB_SARADC_SAR2_PATT_TAB>::from_ptr(self.ptr.wrapping_add(44 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2c..0x3c - "]
    #[inline(always)]
    pub fn apb_saradc_sar2_patt_tab_iter(self) -> crate::ArrayIter<APB_SARADC_SAR2_PATT_TAB> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(44), 4, 4) }
    }
    #[doc = "0x3c - "]
    #[inline(always)]
    pub const fn apll_tick_conf(self) -> APLL_TICK_CONF {
        unsafe { <APLL_TICK_CONF>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x7c - "]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
}
#[doc = "Read-write, reset value `0x2000`. Fields: [`R`](sysclk_conf::R), [`W`](sysclk_conf::W)."]
pub type SYSCLK_CONF = crate::Reg<sysclk_conf::SYSCLK_CONF_SPEC>;
#[doc = ""]
pub mod sysclk_conf;
#[doc = "Read-write, reset value `0x27`. Fields: [`R`](xtal_tick_conf::R), [`W`](xtal_tick_conf::W)."]
pub type XTAL_TICK_CONF = crate::Reg<xtal_tick_conf::XTAL_TICK_CONF_SPEC>;
#[doc = ""]
pub mod xtal_tick_conf;
#[doc = "Read-write, reset value `0x4f`. Fields: [`R`](pll_tick_conf::R), [`W`](pll_tick_conf::W)."]
pub type PLL_TICK_CONF = crate::Reg<pll_tick_conf::PLL_TICK_CONF_SPEC>;
#[doc = ""]
pub mod pll_tick_conf;
#[doc = "Read-write, reset value `0x0b`. Fields: [`R`](ck8m_tick_conf::R), [`W`](ck8m_tick_conf::W)."]
pub type CK8M_TICK_CONF = crate::Reg<ck8m_tick_conf::CK8M_TICK_CONF_SPEC>;
#[doc = ""]
pub mod ck8m_tick_conf;
#[doc = "Read-write, reset value `0x007f_8240`. Fields: [`R`](apb_saradc_ctrl::R), [`W`](apb_saradc_ctrl::W)."]
pub type APB_SARADC_CTRL = crate::Reg<apb_saradc_ctrl::APB_SARADC_CTRL_SPEC>;
#[doc = ""]
pub mod apb_saradc_ctrl;
#[doc = "Read-write, reset value `0x01fe`. Fields: [`R`](apb_saradc_ctrl2::R), [`W`](apb_saradc_ctrl2::W)."]
pub type APB_SARADC_CTRL2 = crate::Reg<apb_saradc_ctrl2::APB_SARADC_CTRL2_SPEC>;
#[doc = ""]
pub mod apb_saradc_ctrl2;
#[doc = "Read-write, reset value `0x0208_ff08`. Fields: [`R`](apb_saradc_fsm::R), [`W`](apb_saradc_fsm::W)."]
pub type APB_SARADC_FSM = crate::Reg<apb_saradc_fsm::APB_SARADC_FSM_SPEC>;
#[doc = ""]
pub mod apb_saradc_fsm;
#[doc = "Read-write, reset value `0x0f0f_0f0f`. Fields: [`R`](apb_saradc_sar1_patt_tab::R), [`W`](apb_saradc_sar1_patt_tab::W)."]
pub type APB_SARADC_SAR1_PATT_TAB =
    crate::Reg<apb_saradc_sar1_patt_tab::APB_SARADC_SAR1_PATT_TAB_SPEC>;
#[doc = ""]
pub mod apb_saradc_sar1_patt_tab;
#[doc = "Read-write, reset value `0x0f0f_0f0f`. Fields: [`R`](apb_saradc_sar2_patt_tab::R), [`W`](apb_saradc_sar2_patt_tab::W)."]
pub type APB_SARADC_SAR2_PATT_TAB =
    crate::Reg<apb_saradc_sar2_patt_tab::APB_SARADC_SAR2_PATT_TAB_SPEC>;
#[doc = ""]
pub mod apb_saradc_sar2_patt_tab;
#[doc = "Read-write, reset value `0x63`. Fields: [`R`](apll_tick_conf::R), [`W`](apll_tick_conf::W)."]
pub type APLL_TICK_CONF = crate::Reg<apll_tick_conf::APLL_TICK_CONF_SPEC>;
#[doc = ""]
pub mod apll_tick_conf;
#[doc = "Read-write, reset value `0`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = ""]
pub mod date;
