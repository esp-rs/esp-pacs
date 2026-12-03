#[doc = "Register `RAW_INTS` reader"]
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
    #[doc = "Bits 0:31 - It indicates raw ints."]
    #[inline(always)]
    pub fn raw_ints(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`RAW_INTS` register"]
pub struct RAW_INTS_SPEC;
unsafe impl crate::RegisterSpec for RAW_INTS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
