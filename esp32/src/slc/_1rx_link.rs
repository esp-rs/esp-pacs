#[doc = "Register `_1RX_LINK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `_1RX_LINK` writer"]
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
    #[doc = "Bits 0:19"]
    #[inline(always)]
    pub fn slc1_rxlink_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x000f_ffff)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn slc1_bt_packet(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn slc1_rxlink_stop(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn slc1_rxlink_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn slc1_rxlink_restart(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn slc1_rxlink_park(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:19"]
    #[inline(always)]
    pub fn slc1_rxlink_addr(&mut self) -> crate::FieldWriter<'_, _1RX_LINK_SPEC, 20, u32> {
        <crate::FieldWriter<'_, _1RX_LINK_SPEC, 20, u32>>::new(self, 0)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn slc1_bt_packet(&mut self) -> crate::BitWriter<'_, _1RX_LINK_SPEC> {
        <crate::BitWriter<'_, _1RX_LINK_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn slc1_rxlink_stop(&mut self) -> crate::BitWriter<'_, _1RX_LINK_SPEC> {
        <crate::BitWriter<'_, _1RX_LINK_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn slc1_rxlink_start(&mut self) -> crate::BitWriter<'_, _1RX_LINK_SPEC> {
        <crate::BitWriter<'_, _1RX_LINK_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn slc1_rxlink_restart(&mut self) -> crate::BitWriter<'_, _1RX_LINK_SPEC> {
        <crate::BitWriter<'_, _1RX_LINK_SPEC>>::new(self, 30)
    }
}
#[doc = "`_1RX_LINK` register"]
pub struct _1RX_LINK_SPEC;
unsafe impl crate::RegisterSpec for _1RX_LINK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0010_0000;
}
