#[doc = "Register `IRAM_DRAM_AHB_SEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IRAM_DRAM_AHB_SEL` writer"]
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
    pub fn mask_pro_iram(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn mask_app_iram(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn mask_pro_dram(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn mask_app_dram(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn mask_ahb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:6"]
    #[inline(always)]
    pub fn mac_dump_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 3) as u8)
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
    pub fn mask_pro_iram(&mut self) -> crate::BitWriter<'_, IRAM_DRAM_AHB_SEL_SPEC> {
        <crate::BitWriter<'_, IRAM_DRAM_AHB_SEL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn mask_app_iram(&mut self) -> crate::BitWriter<'_, IRAM_DRAM_AHB_SEL_SPEC> {
        <crate::BitWriter<'_, IRAM_DRAM_AHB_SEL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn mask_pro_dram(&mut self) -> crate::BitWriter<'_, IRAM_DRAM_AHB_SEL_SPEC> {
        <crate::BitWriter<'_, IRAM_DRAM_AHB_SEL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn mask_app_dram(&mut self) -> crate::BitWriter<'_, IRAM_DRAM_AHB_SEL_SPEC> {
        <crate::BitWriter<'_, IRAM_DRAM_AHB_SEL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn mask_ahb(&mut self) -> crate::BitWriter<'_, IRAM_DRAM_AHB_SEL_SPEC> {
        <crate::BitWriter<'_, IRAM_DRAM_AHB_SEL_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 5:6"]
    #[inline(always)]
    pub fn mac_dump_mode(&mut self) -> crate::FieldWriter<'_, IRAM_DRAM_AHB_SEL_SPEC, 2> {
        <crate::FieldWriter<'_, IRAM_DRAM_AHB_SEL_SPEC, 2>>::new(self, 5)
    }
}
#[doc = "`IRAM_DRAM_AHB_SEL` register"]
pub struct IRAM_DRAM_AHB_SEL_SPEC;
unsafe impl crate::RegisterSpec for IRAM_DRAM_AHB_SEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
