#[doc = "Register `CPU_CORESTALLED_ST` reader"]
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
    #[doc = "Bit 0 - hp core0 corestalled status"]
    #[inline(always)]
    pub fn reg_core0_corestalled_st(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - hp core1 corestalled status"]
    #[inline(always)]
    pub fn reg_core1_corestalled_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
#[doc = "`CPU_CORESTALLED_ST` register"]
pub struct CPU_CORESTALLED_ST_SPEC;
unsafe impl crate::RegisterSpec for CPU_CORESTALLED_ST_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
