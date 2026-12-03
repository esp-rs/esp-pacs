#[doc = "Register `SLCCONF1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLCCONF1` writer"]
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
    #[doc = "Bit 3 - Please initialize to 0, and do not modify it."]
    #[inline(always)]
    pub fn sdio_sdio_cmd_hold_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Please initialize to 0, and do not modify it."]
    #[inline(always)]
    pub fn sdio_slc0_len_auto_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Please initialize to 0, and do not modify it."]
    #[inline(always)]
    pub fn sdio_slc0_tx_stitch_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Please initialize to 0, and do not modify it."]
    #[inline(always)]
    pub fn sdio_slc0_rx_stitch_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 19 - Configures the polarity of interrupt to host."]
    #[inline(always)]
    pub fn sdio_host_int_level_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Please initialize to 0, and do not modify it."]
    #[inline(always)]
    pub fn sdio_slc1_tx_stitch_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Please initialize to 0, and do not modify it."]
    #[inline(always)]
    pub fn sdio_slc1_rx_stitch_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 3 - Please initialize to 0, and do not modify it."]
    #[inline(always)]
    pub fn sdio_sdio_cmd_hold_en(&mut self) -> crate::BitWriter<'_, SLCCONF1_SPEC> {
        <crate::BitWriter<'_, SLCCONF1_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Please initialize to 0, and do not modify it."]
    #[inline(always)]
    pub fn sdio_slc0_len_auto_clr(&mut self) -> crate::BitWriter<'_, SLCCONF1_SPEC> {
        <crate::BitWriter<'_, SLCCONF1_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Please initialize to 0, and do not modify it."]
    #[inline(always)]
    pub fn sdio_slc0_tx_stitch_en(&mut self) -> crate::BitWriter<'_, SLCCONF1_SPEC> {
        <crate::BitWriter<'_, SLCCONF1_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Please initialize to 0, and do not modify it."]
    #[inline(always)]
    pub fn sdio_slc0_rx_stitch_en(&mut self) -> crate::BitWriter<'_, SLCCONF1_SPEC> {
        <crate::BitWriter<'_, SLCCONF1_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 19 - Configures the polarity of interrupt to host."]
    #[inline(always)]
    pub fn sdio_host_int_level_sel(&mut self) -> crate::BitWriter<'_, SLCCONF1_SPEC> {
        <crate::BitWriter<'_, SLCCONF1_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Please initialize to 0, and do not modify it."]
    #[inline(always)]
    pub fn sdio_slc1_tx_stitch_en(&mut self) -> crate::BitWriter<'_, SLCCONF1_SPEC> {
        <crate::BitWriter<'_, SLCCONF1_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Please initialize to 0, and do not modify it."]
    #[inline(always)]
    pub fn sdio_slc1_rx_stitch_en(&mut self) -> crate::BitWriter<'_, SLCCONF1_SPEC> {
        <crate::BitWriter<'_, SLCCONF1_SPEC>>::new(self, 21)
    }
}
#[doc = "`SLCCONF1` register"]
pub struct SLCCONF1_SPEC;
unsafe impl crate::RegisterSpec for SLCCONF1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0030_0078;
}
