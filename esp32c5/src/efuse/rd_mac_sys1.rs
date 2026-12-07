#[doc = "Register `RD_MAC_SYS1` reader"]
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
    #[doc = "Bits 0:15 - Represents MAC address. High 16-bit."]
    #[inline(always)]
    pub fn mac_1(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Represents the extended bits of MAC address."]
    #[inline(always)]
    pub fn mac_ext(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[doc = "`RD_MAC_SYS1` register"]
pub struct RD_MAC_SYS1_SPEC;
unsafe impl crate::RegisterSpec for RD_MAC_SYS1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
