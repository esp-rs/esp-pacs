#[doc = "Register `CORE_1_RCD_PDEBUGSP` reader"]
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
    #[doc = "Bits 0:31 - Represents SP."]
    #[inline(always)]
    pub fn core_1_rcd_pdebugsp(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`CORE_1_RCD_PDEBUGSP` register"]
pub struct CORE_1_RCD_PDEBUGSP_SPEC;
unsafe impl crate::RegisterSpec for CORE_1_RCD_PDEBUGSP_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
