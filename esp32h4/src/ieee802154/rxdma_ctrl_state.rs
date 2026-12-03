#[doc = "Register `RXDMA_CTRL_STATE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RXDMA_CTRL_STATE` writer"]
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
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn rxdma_water_level(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 16:20"]
    #[inline(always)]
    pub fn rxdma_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x1f) as u8)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn rxdma_append_lqi_offset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn rxdma_append_freq_offset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn rxdma_freq_offset_is_rxfilter_info(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn rxdma_water_level(&mut self) -> crate::FieldWriter<'_, RXDMA_CTRL_STATE_SPEC, 3> {
        <crate::FieldWriter<'_, RXDMA_CTRL_STATE_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 16:20"]
    #[inline(always)]
    pub fn rxdma_state(&mut self) -> crate::FieldWriter<'_, RXDMA_CTRL_STATE_SPEC, 5> {
        <crate::FieldWriter<'_, RXDMA_CTRL_STATE_SPEC, 5>>::new(self, 16)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn rxdma_append_lqi_offset(&mut self) -> crate::BitWriter<'_, RXDMA_CTRL_STATE_SPEC> {
        <crate::BitWriter<'_, RXDMA_CTRL_STATE_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn rxdma_append_freq_offset(&mut self) -> crate::BitWriter<'_, RXDMA_CTRL_STATE_SPEC> {
        <crate::BitWriter<'_, RXDMA_CTRL_STATE_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn rxdma_freq_offset_is_rxfilter_info(
        &mut self,
    ) -> crate::BitWriter<'_, RXDMA_CTRL_STATE_SPEC> {
        <crate::BitWriter<'_, RXDMA_CTRL_STATE_SPEC>>::new(self, 26)
    }
}
#[doc = "`RXDMA_CTRL_STATE` register"]
pub struct RXDMA_CTRL_STATE_SPEC;
unsafe impl crate::RegisterSpec for RXDMA_CTRL_STATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
