#[doc = "Register `DEVICE_ID_VERSION` reader"]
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
    #[doc = "Bits 0:15 - Represents whether CAN IP function is mapped correctly on its base address."]
    #[inline(always)]
    pub fn device_id(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:23 - TWAI FD IP version"]
    #[inline(always)]
    pub fn ver_minor(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - TWAI FD IP version"]
    #[inline(always)]
    pub fn ver_major(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
#[doc = "`DEVICE_ID_VERSION` register"]
pub struct DEVICE_ID_VERSION_SPEC;
unsafe impl crate::RegisterSpec for DEVICE_ID_VERSION_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x0204_cafd;
}
