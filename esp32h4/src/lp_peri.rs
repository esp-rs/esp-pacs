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
    #[doc = "0x00 - configure peri in lp system clk enable"]
    #[inline(always)]
    pub const fn clk_en(self) -> CLK_EN {
        unsafe { <CLK_EN>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - configure peri in lp system reset enable"]
    #[inline(always)]
    pub const fn reset_en(self) -> RESET_EN {
        unsafe { <RESET_EN>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x10 - LP Peripherals PMS configuration register"]
    #[inline(always)]
    pub const fn lp_peri_pms_conf(self) -> LP_PERI_PMS_CONF {
        unsafe { <LP_PERI_PMS_CONF>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - LP Peripherals PMS exception info record register"]
    #[inline(always)]
    pub const fn lp_peri_pms_exception_info(self) -> LP_PERI_PMS_EXCEPTION_INFO {
        unsafe { <LP_PERI_PMS_EXCEPTION_INFO>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - APM interrupt enable register"]
    #[inline(always)]
    pub const fn peri_pms_int_en(self) -> PERI_PMS_INT_EN {
        unsafe { <PERI_PMS_INT_EN>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x20 - record the lp cpu interrupt"]
    #[inline(always)]
    pub const fn interrupt_source(self) -> INTERRUPT_SOURCE {
        unsafe { <INTERRUPT_SOURCE>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x3fc - version register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "configure peri in lp system clk enable\n\nRead-write, reset value `0x4f80_0000`. Fields: [`R`](clk_en::R), [`W`](clk_en::W)."]
pub type CLK_EN = crate::Reg<clk_en::CLK_EN_SPEC>;
#[doc = "configure peri in lp system clk enable"]
pub mod clk_en;
#[doc = "configure peri in lp system reset enable\n\nRead-write, reset value `0`. Fields: [`R`](reset_en::R), [`W`](reset_en::W)."]
pub type RESET_EN = crate::Reg<reset_en::RESET_EN_SPEC>;
#[doc = "configure peri in lp system reset enable"]
pub mod reset_en;
#[doc = "LP Peripherals PMS configuration register\n\nWrite-only, reset value `0`. Fields: [`W`](lp_peri_pms_conf::W)."]
pub type LP_PERI_PMS_CONF = crate::Reg<lp_peri_pms_conf::LP_PERI_PMS_CONF_SPEC>;
#[doc = "LP Peripherals PMS configuration register"]
pub mod lp_peri_pms_conf;
#[doc = "LP Peripherals PMS exception info record register\n\nRead-only, reset value `0`. Fields: [`R`](lp_peri_pms_exception_info::R)."]
pub type LP_PERI_PMS_EXCEPTION_INFO =
    crate::Reg<lp_peri_pms_exception_info::LP_PERI_PMS_EXCEPTION_INFO_SPEC>;
#[doc = "LP Peripherals PMS exception info record register"]
pub mod lp_peri_pms_exception_info;
#[doc = "APM interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](peri_pms_int_en::R), [`W`](peri_pms_int_en::W)."]
pub type PERI_PMS_INT_EN = crate::Reg<peri_pms_int_en::PERI_PMS_INT_EN_SPEC>;
#[doc = "APM interrupt enable register"]
pub mod peri_pms_int_en;
#[doc = "record the lp cpu interrupt\n\nRead-only, reset value `0`. Fields: [`R`](interrupt_source::R)."]
pub type INTERRUPT_SOURCE = crate::Reg<interrupt_source::INTERRUPT_SOURCE_SPEC>;
#[doc = "record the lp cpu interrupt"]
pub mod interrupt_source;
pub use crate::dma::{date, DATE};
