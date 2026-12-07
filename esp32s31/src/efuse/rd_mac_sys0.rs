#[doc = "Register `RD_MAC_SYS0` reader"]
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
    #[doc = "Bits 0:31 - Represents MAC address. Low 32-bit."]
    #[inline(always)]
    pub fn mac_0(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`RD_MAC_SYS0` register"]
pub struct RD_MAC_SYS0_SPEC;
unsafe impl crate::RegisterSpec for RD_MAC_SYS0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
