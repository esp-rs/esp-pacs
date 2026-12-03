#[doc = "Register `RD_MAC_SYS2` reader"]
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
    #[doc = "Bits 0:13 - Reserved."]
    #[inline(always)]
    pub fn mac_reserved_0(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x3fff) as u16)
    }
    #[doc = "Bits 14:31 - Reserved."]
    #[inline(always)]
    pub fn mac_reserved_1(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 14) & 0x0003_ffff)
    }
}
#[doc = "`RD_MAC_SYS2` register"]
pub struct RD_MAC_SYS2_SPEC;
unsafe impl crate::RegisterSpec for RD_MAC_SYS2_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
