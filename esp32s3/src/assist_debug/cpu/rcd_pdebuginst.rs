#[doc = "Register `RCD_PDEBUGINST` reader"]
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
    #[doc = "Bits 0:31 - core0 pdebuginst"]
    #[inline(always)]
    pub fn rcd_pdebuginst(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`RCD_PDEBUGINST` register"]
pub struct RCD_PDEBUGINST_SPEC;
unsafe impl crate::RegisterSpec for RCD_PDEBUGINST_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
