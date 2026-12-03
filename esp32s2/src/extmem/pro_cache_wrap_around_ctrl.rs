#[doc = "Register `PRO_CACHE_WRAP_AROUND_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PRO_CACHE_WRAP_AROUND_CTRL` writer"]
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
    #[doc = "Bit 0 - The bit is used to enable wrap around mode when read data from flash."]
    #[inline(always)]
    pub fn pro_cache_flash_wrap_around(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The bit is used to enable wrap around mode when read data from spiram."]
    #[inline(always)]
    pub fn pro_cache_sram_rd_wrap_around(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - The bit is used to enable wrap around mode when read data from flash."]
    #[inline(always)]
    pub fn pro_cache_flash_wrap_around(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CACHE_WRAP_AROUND_CTRL_SPEC> {
        <crate::BitWriter<'_, PRO_CACHE_WRAP_AROUND_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The bit is used to enable wrap around mode when read data from spiram."]
    #[inline(always)]
    pub fn pro_cache_sram_rd_wrap_around(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CACHE_WRAP_AROUND_CTRL_SPEC> {
        <crate::BitWriter<'_, PRO_CACHE_WRAP_AROUND_CTRL_SPEC>>::new(self, 1)
    }
}
#[doc = "`PRO_CACHE_WRAP_AROUND_CTRL` register"]
pub struct PRO_CACHE_WRAP_AROUND_CTRL_SPEC;
unsafe impl crate::RegisterSpec for PRO_CACHE_WRAP_AROUND_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
