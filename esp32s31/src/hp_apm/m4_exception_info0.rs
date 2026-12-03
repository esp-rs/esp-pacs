#[doc = "Register `M4_EXCEPTION_INFO0` reader"]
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
    #[doc = "Bits 0:15 - Represents exception region."]
    #[inline(always)]
    pub fn m4_exception_region(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:17 - Represents exception mode."]
    #[inline(always)]
    pub fn m4_exception_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:23 - Represents exception id information."]
    #[inline(always)]
    pub fn m4_exception_id(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0x3f) as u8)
    }
}
#[doc = "`M4_EXCEPTION_INFO0` register"]
pub struct M4_EXCEPTION_INFO0_SPEC;
unsafe impl crate::RegisterSpec for M4_EXCEPTION_INFO0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
