#[doc = "Register `MODEM_BUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MODEM_BUS` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 31 - enable modem sync bridge or not 1: enable 0: disable"]
    #[inline(always)]
    pub fn modem_sync_bridge_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 31 - enable modem sync bridge or not 1: enable 0: disable"]
    #[inline(always)]
    pub fn modem_sync_bridge_en(&mut self) -> crate::BitWriter<'_, MODEM_BUS_SPEC> {
        <crate::BitWriter<'_, MODEM_BUS_SPEC>>::new(self, 31)
    }
}
#[doc = "`MODEM_BUS` register"]
pub struct MODEM_BUS_SPEC;
unsafe impl crate::RegisterSpec for MODEM_BUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
