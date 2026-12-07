#[doc = "Register `RD_MAC_SYS4` reader"]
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
    #[doc = "Bits 5:20 - Represents the threshold of power glitch monitor.\\\\"]
    #[inline(always)]
    pub fn pvt_limit(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 5) & 0xffff) as u16)
    }
    #[doc = "Bit 21 - Represents whether to trigger reset or charge pump when PVT power glitch happened.\\\\ 1:Trigger charge pump. \\\\ 0:Trigger reset\\\\"]
    #[inline(always)]
    pub fn pvt_glitch_charge_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bits 22:23 - Represents the configuration of glitch mode.\\\\"]
    #[inline(always)]
    pub fn pvt_glitch_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bits 24:31 - Represents the configuration voltage monitor limit for charge pump.\\\\"]
    #[inline(always)]
    pub fn pvt_pump_limit(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
#[doc = "`RD_MAC_SYS4` register"]
pub struct RD_MAC_SYS4_SPEC;
unsafe impl crate::RegisterSpec for RD_MAC_SYS4_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
