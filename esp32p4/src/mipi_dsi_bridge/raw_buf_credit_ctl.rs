#[doc = "Register `RAW_BUF_CREDIT_CTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RAW_BUF_CREDIT_CTL` writer"]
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
    #[doc = "Bits 0:14 - this field configures the threshold whether dsi_bridge fifo can receive one more 64-bit, valid only when dsi_bridge as flow controller"]
    #[inline(always)]
    pub fn credit_thrd(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x7fff) as u16)
    }
    #[doc = "Bits 16:30 - this field configures the threshold whether dsi_bridge fifo can receive one more dma burst, valid only when dsi_bridge as flow controller"]
    #[inline(always)]
    pub fn credit_burst_thrd(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0x7fff) as u16)
    }
    #[doc = "Bit 31 - this bit configures internal credit cnt clear, 0: non, 1: reset. valid only when dsi_bridge as flow controller"]
    #[inline(always)]
    pub fn credit_reset(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:14 - this field configures the threshold whether dsi_bridge fifo can receive one more 64-bit, valid only when dsi_bridge as flow controller"]
    #[inline(always)]
    pub fn credit_thrd(&mut self) -> crate::FieldWriter<'_, RAW_BUF_CREDIT_CTL_SPEC, 15, u16> {
        <crate::FieldWriter<'_, RAW_BUF_CREDIT_CTL_SPEC, 15, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:30 - this field configures the threshold whether dsi_bridge fifo can receive one more dma burst, valid only when dsi_bridge as flow controller"]
    #[inline(always)]
    pub fn credit_burst_thrd(
        &mut self,
    ) -> crate::FieldWriter<'_, RAW_BUF_CREDIT_CTL_SPEC, 15, u16> {
        <crate::FieldWriter<'_, RAW_BUF_CREDIT_CTL_SPEC, 15, u16>>::new(self, 16)
    }
    #[doc = "Bit 31 - this bit configures internal credit cnt clear, 0: non, 1: reset. valid only when dsi_bridge as flow controller"]
    #[inline(always)]
    pub fn credit_reset(&mut self) -> crate::BitWriter<'_, RAW_BUF_CREDIT_CTL_SPEC> {
        <crate::BitWriter<'_, RAW_BUF_CREDIT_CTL_SPEC>>::new(self, 31)
    }
}
#[doc = "`RAW_BUF_CREDIT_CTL` register"]
pub struct RAW_BUF_CREDIT_CTL_SPEC;
unsafe impl crate::RegisterSpec for RAW_BUF_CREDIT_CTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0320_0400;
}
