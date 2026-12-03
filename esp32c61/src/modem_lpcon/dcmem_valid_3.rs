#[doc = "Register `DCMEM_VALID_3` reader"]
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
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn dcmem_valid_3(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`DCMEM_VALID_3` register"]
pub struct DCMEM_VALID_3_SPEC;
unsafe impl crate::RegisterSpec for DCMEM_VALID_3_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
