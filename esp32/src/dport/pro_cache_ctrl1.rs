#[doc = "Register `PRO_CACHE_CTRL1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PRO_CACHE_CTRL1` writer"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn pro_cache_mask_iram0(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn pro_cache_mask_iram1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn pro_cache_mask_irom0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn pro_cache_mask_dram1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn pro_cache_mask_drom0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn pro_cache_mask_opsdram(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:8"]
    #[inline(always)]
    pub fn pro_cmmu_sram_page_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 7) as u8)
    }
    #[doc = "Bits 9:10"]
    #[inline(always)]
    pub fn pro_cmmu_flash_page_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 3) as u8)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn pro_cmmu_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn pro_cmmu_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn pro_cache_mmu_ia_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn pro_cache_mask_iram0(&mut self) -> crate::BitWriter<'_, PRO_CACHE_CTRL1_SPEC> {
        <crate::BitWriter<'_, PRO_CACHE_CTRL1_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn pro_cache_mask_iram1(&mut self) -> crate::BitWriter<'_, PRO_CACHE_CTRL1_SPEC> {
        <crate::BitWriter<'_, PRO_CACHE_CTRL1_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn pro_cache_mask_irom0(&mut self) -> crate::BitWriter<'_, PRO_CACHE_CTRL1_SPEC> {
        <crate::BitWriter<'_, PRO_CACHE_CTRL1_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn pro_cache_mask_dram1(&mut self) -> crate::BitWriter<'_, PRO_CACHE_CTRL1_SPEC> {
        <crate::BitWriter<'_, PRO_CACHE_CTRL1_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn pro_cache_mask_drom0(&mut self) -> crate::BitWriter<'_, PRO_CACHE_CTRL1_SPEC> {
        <crate::BitWriter<'_, PRO_CACHE_CTRL1_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn pro_cache_mask_opsdram(&mut self) -> crate::BitWriter<'_, PRO_CACHE_CTRL1_SPEC> {
        <crate::BitWriter<'_, PRO_CACHE_CTRL1_SPEC>>::new(self, 5)
    }
    #[doc = "Bits 6:8"]
    #[inline(always)]
    pub fn pro_cmmu_sram_page_mode(&mut self) -> crate::FieldWriter<'_, PRO_CACHE_CTRL1_SPEC, 3> {
        <crate::FieldWriter<'_, PRO_CACHE_CTRL1_SPEC, 3>>::new(self, 6)
    }
    #[doc = "Bits 9:10"]
    #[inline(always)]
    pub fn pro_cmmu_flash_page_mode(&mut self) -> crate::FieldWriter<'_, PRO_CACHE_CTRL1_SPEC, 2> {
        <crate::FieldWriter<'_, PRO_CACHE_CTRL1_SPEC, 2>>::new(self, 9)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn pro_cmmu_force_on(&mut self) -> crate::BitWriter<'_, PRO_CACHE_CTRL1_SPEC> {
        <crate::BitWriter<'_, PRO_CACHE_CTRL1_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn pro_cmmu_pd(&mut self) -> crate::BitWriter<'_, PRO_CACHE_CTRL1_SPEC> {
        <crate::BitWriter<'_, PRO_CACHE_CTRL1_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn pro_cache_mmu_ia_clr(&mut self) -> crate::BitWriter<'_, PRO_CACHE_CTRL1_SPEC> {
        <crate::BitWriter<'_, PRO_CACHE_CTRL1_SPEC>>::new(self, 13)
    }
}
#[doc = "`PRO_CACHE_CTRL1` register"]
pub struct PRO_CACHE_CTRL1_SPEC;
unsafe impl crate::RegisterSpec for PRO_CACHE_CTRL1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x08ff;
}
