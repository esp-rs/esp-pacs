#[doc = "Register `HP_PAD_PARLIO_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HP_PAD_PARLIO_CTRL` writer"]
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
    #[doc = "Bit 30 - PARLIO TX Clock From Pad Enable."]
    #[inline(always)]
    pub fn hp_pad_parlio_tx_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - PARLIO RX Clock From Pad Enable."]
    #[inline(always)]
    pub fn hp_pad_parlio_rx_clk_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 30 - PARLIO TX Clock From Pad Enable."]
    #[inline(always)]
    pub fn hp_pad_parlio_tx_clk_en(&mut self) -> crate::BitWriter<'_, HP_PAD_PARLIO_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_PAD_PARLIO_CTRL_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - PARLIO RX Clock From Pad Enable."]
    #[inline(always)]
    pub fn hp_pad_parlio_rx_clk_en(&mut self) -> crate::BitWriter<'_, HP_PAD_PARLIO_CTRL_SPEC> {
        <crate::BitWriter<'_, HP_PAD_PARLIO_CTRL_SPEC>>::new(self, 31)
    }
}
#[doc = "`HP_PAD_PARLIO_CTRL` register"]
pub struct HP_PAD_PARLIO_CTRL_SPEC;
unsafe impl crate::RegisterSpec for HP_PAD_PARLIO_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xc000_0000;
}
