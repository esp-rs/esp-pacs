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
    #[doc = "0x00 - need_des"]
    #[inline(always)]
    pub const fn ver_date(self) -> VER_DATE {
        unsafe { <VER_DATE>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - ANALOG DCDC 2 related status"]
    #[inline(always)]
    pub const fn dcdc_top_2_sts(self) -> DCDC_TOP_2_STS {
        unsafe { <DCDC_TOP_2_STS>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - ANALOG DCDC 2 related CONFIG"]
    #[inline(always)]
    pub const fn dcdc_top_2_cfg(self) -> DCDC_TOP_2_CFG {
        unsafe { <DCDC_TOP_2_CFG>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - ANALOG PM TOP related status"]
    #[inline(always)]
    pub const fn pm_top_sts(self) -> PM_TOP_STS {
        unsafe { <PM_TOP_STS>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - ANALOG PM TOP related CONFIG"]
    #[inline(always)]
    pub const fn pm_top_cfg(self) -> PM_TOP_CFG {
        unsafe { <PM_TOP_CFG>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
}
#[doc = "need_des\n\nRead-write, reset value `0x0025_0704`. Fields: [`R`](ver_date::R), [`W`](ver_date::W)."]
pub type VER_DATE = crate::Reg<ver_date::VER_DATE_SPEC>;
#[doc = "need_des"]
pub mod ver_date;
#[doc = "ANALOG DCDC 2 related status\n\nRead-only, reset value `0`. Fields: [`R`](dcdc_top_2_sts::R)."]
pub type DCDC_TOP_2_STS = crate::Reg<dcdc_top_2_sts::DCDC_TOP_2_STS_SPEC>;
#[doc = "ANALOG DCDC 2 related status"]
pub mod dcdc_top_2_sts;
#[doc = "ANALOG DCDC 2 related CONFIG\n\nRead-write, reset value `0x03`. Fields: [`R`](dcdc_top_2_cfg::R), [`W`](dcdc_top_2_cfg::W)."]
pub type DCDC_TOP_2_CFG = crate::Reg<dcdc_top_2_cfg::DCDC_TOP_2_CFG_SPEC>;
#[doc = "ANALOG DCDC 2 related CONFIG"]
pub mod dcdc_top_2_cfg;
#[doc = "ANALOG PM TOP related status\n\nRead-only, reset value `0`. Fields: [`R`](pm_top_sts::R)."]
pub type PM_TOP_STS = crate::Reg<pm_top_sts::PM_TOP_STS_SPEC>;
#[doc = "ANALOG PM TOP related status"]
pub mod pm_top_sts;
#[doc = "ANALOG PM TOP related CONFIG\n\nRead-write, reset value `0x03`. Fields: [`R`](pm_top_cfg::R), [`W`](pm_top_cfg::W)."]
pub type PM_TOP_CFG = crate::Reg<pm_top_cfg::PM_TOP_CFG_SPEC>;
#[doc = "ANALOG PM TOP related CONFIG"]
pub mod pm_top_cfg;
