#[doc = "Register `BLK0_RDATA4` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLK0_RDATA4` writer"]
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
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn rd_clk8m_freq(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn rd_adc_vref(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn rd_reserve_0_141(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn rd_xpd_sdio(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn rd_xpd_sdio_tieh(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn rd_xpd_sdio_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:31"]
    #[inline(always)]
    pub fn rd_reserve_0_145(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 17) & 0x7fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn rd_adc_vref(&mut self) -> crate::FieldWriter<'_, BLK0_RDATA4_SPEC, 5> {
        <crate::FieldWriter<'_, BLK0_RDATA4_SPEC, 5>>::new(self, 8)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn rd_reserve_0_141(&mut self) -> crate::BitWriter<'_, BLK0_RDATA4_SPEC> {
        <crate::BitWriter<'_, BLK0_RDATA4_SPEC>>::new(self, 13)
    }
    #[doc = "Bits 17:31"]
    #[inline(always)]
    pub fn rd_reserve_0_145(&mut self) -> crate::FieldWriter<'_, BLK0_RDATA4_SPEC, 15, u16> {
        <crate::FieldWriter<'_, BLK0_RDATA4_SPEC, 15, u16>>::new(self, 17)
    }
}
#[doc = "`BLK0_RDATA4` register"]
pub struct BLK0_RDATA4_SPEC;
unsafe impl crate::RegisterSpec for BLK0_RDATA4_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
