#[doc = "Register `EXCEPTION_INFO0` reader"]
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
    #[doc = "Bits 0:7 - Represents the region where an exception occurs."]
    #[inline(always)]
    pub fn exception_region(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 16:17 - Represents the master's security mode when an exception occurs."]
    #[inline(always)]
    pub fn exception_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:22 - Represents master ID when an exception occurs."]
    #[inline(always)]
    pub fn exception_id(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0x1f) as u8)
    }
}
#[doc = "`EXCEPTION_INFO0` register"]
pub struct EXCEPTION_INFO0_SPEC;
unsafe impl crate::RegisterSpec for EXCEPTION_INFO0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
