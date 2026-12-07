#[doc = "Register `CORE_0_DEBUG_MODE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Represents whether RISC-V CPU (HP CPU) is in debugging mode.\\\\ 1: In debugging mode\\\\ 0: Not in debugging mode\\\\"]
    #[inline(always)]
    pub fn core_0_debug_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Represents the status of the RISC-V CPU (HP CPU) debug module.\\\\ 1: Active status\\\\ Other: Inactive status\\\\"]
    #[inline(always)]
    pub fn core_0_debug_module_active(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
#[doc = "`CORE_0_DEBUG_MODE` register"]
pub struct CORE_0_DEBUG_MODE_SPEC;
unsafe impl crate::RegisterSpec for CORE_0_DEBUG_MODE_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
