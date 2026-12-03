#[doc = "Register `PRO_CACHE_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PRO_CACHE_CTRL` writer"]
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
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn pro_cache_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn pro_cache_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn pro_cache_flush_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn pro_cache_flush_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn pro_cache_lock_0_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn pro_cache_lock_1_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn pro_cache_lock_2_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn pro_cache_lock_3_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn pro_single_iram_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn pro_dram_split(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn pro_ahb_spi_req(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn pro_slave_req(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn ahb_spi_req(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn slave_req(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn pro_dram_hl(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn pro_cache_mode(&mut self) -> crate::BitWriter<'_, PRO_CACHE_CTRL_SPEC> {
        <crate::BitWriter<'_, PRO_CACHE_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn pro_cache_enable(&mut self) -> crate::BitWriter<'_, PRO_CACHE_CTRL_SPEC> {
        <crate::BitWriter<'_, PRO_CACHE_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn pro_cache_flush_ena(&mut self) -> crate::BitWriter<'_, PRO_CACHE_CTRL_SPEC> {
        <crate::BitWriter<'_, PRO_CACHE_CTRL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn pro_cache_lock_0_en(&mut self) -> crate::BitWriter<'_, PRO_CACHE_CTRL_SPEC> {
        <crate::BitWriter<'_, PRO_CACHE_CTRL_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn pro_cache_lock_1_en(&mut self) -> crate::BitWriter<'_, PRO_CACHE_CTRL_SPEC> {
        <crate::BitWriter<'_, PRO_CACHE_CTRL_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn pro_cache_lock_2_en(&mut self) -> crate::BitWriter<'_, PRO_CACHE_CTRL_SPEC> {
        <crate::BitWriter<'_, PRO_CACHE_CTRL_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn pro_cache_lock_3_en(&mut self) -> crate::BitWriter<'_, PRO_CACHE_CTRL_SPEC> {
        <crate::BitWriter<'_, PRO_CACHE_CTRL_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn pro_single_iram_ena(&mut self) -> crate::BitWriter<'_, PRO_CACHE_CTRL_SPEC> {
        <crate::BitWriter<'_, PRO_CACHE_CTRL_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn pro_dram_split(&mut self) -> crate::BitWriter<'_, PRO_CACHE_CTRL_SPEC> {
        <crate::BitWriter<'_, PRO_CACHE_CTRL_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn pro_dram_hl(&mut self) -> crate::BitWriter<'_, PRO_CACHE_CTRL_SPEC> {
        <crate::BitWriter<'_, PRO_CACHE_CTRL_SPEC>>::new(self, 16)
    }
}
#[doc = "`PRO_CACHE_CTRL` register"]
pub struct PRO_CACHE_CTRL_SPEC;
unsafe impl crate::RegisterSpec for PRO_CACHE_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x10;
}
