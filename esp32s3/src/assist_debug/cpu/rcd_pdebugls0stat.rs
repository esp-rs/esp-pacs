#[doc = "Register `RCD_PDEBUGLS0STAT` reader"]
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
    #[doc = "Bits 0:31 - core0_pdebug_s0stat"]
    #[inline(always)]
    pub fn rcd_pdebugls0stat(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`RCD_PDEBUGLS0STAT` register"]
pub struct RCD_PDEBUGLS0STAT_SPEC;
unsafe impl crate::RegisterSpec for RCD_PDEBUGLS0STAT_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
