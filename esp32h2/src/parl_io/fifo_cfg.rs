#[doc = "Register `FIFO_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FIFO_CFG` writer"]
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
    #[doc = "Bit 30 - Set this bit to reset async fifo in tx module."]
    #[inline(always)]
    pub fn tx_fifo_srst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Set this bit to reset async fifo in rx module."]
    #[inline(always)]
    pub fn rx_fifo_srst(&self) -> crate::BitReader {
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
    #[doc = "Bit 30 - Set this bit to reset async fifo in tx module."]
    #[inline(always)]
    pub fn tx_fifo_srst(&mut self) -> crate::BitWriter<'_, FIFO_CFG_SPEC> {
        <crate::BitWriter<'_, FIFO_CFG_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Set this bit to reset async fifo in rx module."]
    #[inline(always)]
    pub fn rx_fifo_srst(&mut self) -> crate::BitWriter<'_, FIFO_CFG_SPEC> {
        <crate::BitWriter<'_, FIFO_CFG_SPEC>>::new(self, 31)
    }
}
#[doc = "`FIFO_CFG` register"]
pub struct FIFO_CFG_SPEC;
unsafe impl crate::RegisterSpec for FIFO_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
