#[doc = "Register `SECURE_STATUS` reader"]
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
    #[doc = "Bits 0:31 - reserved"]
    #[inline(always)]
    pub fn int_secure_status(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`SECURE_STATUS` register"]
pub struct SECURE_STATUS_SPEC;
unsafe impl crate::RegisterSpec for SECURE_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
