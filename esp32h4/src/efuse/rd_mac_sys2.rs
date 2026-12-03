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
    #[doc = "Bits 0:15 - Power glitch monitor threthold."]
    #[inline(always)]
    pub fn pvt_limit(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:22 - Power glitch monitor PVT cell select."]
    #[inline(always)]
    pub fn pvt_cell_select(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x7f) as u8)
    }
    #[doc = "Bits 23:30 - Use to configure voltage monitor limit for charge pump"]
    #[inline(always)]
    pub fn pvt_pump_limit(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 0xff) as u8)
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
