#[doc = "Register `APB_MEM_SEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `APB_MEM_SEL` writer"]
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
    pub fn chan_freq_mem_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn pbus_mem_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn agc_mem_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn cfr_mem_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:19"]
    #[inline(always)]
    pub fn pwr_mem_base(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 4) & 0xffff) as u16)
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
    pub fn chan_freq_mem_en(&mut self) -> crate::BitWriter<'_, APB_MEM_SEL_SPEC> {
        <crate::BitWriter<'_, APB_MEM_SEL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn pbus_mem_en(&mut self) -> crate::BitWriter<'_, APB_MEM_SEL_SPEC> {
        <crate::BitWriter<'_, APB_MEM_SEL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn agc_mem_en(&mut self) -> crate::BitWriter<'_, APB_MEM_SEL_SPEC> {
        <crate::BitWriter<'_, APB_MEM_SEL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn cfr_mem_en(&mut self) -> crate::BitWriter<'_, APB_MEM_SEL_SPEC> {
        <crate::BitWriter<'_, APB_MEM_SEL_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:19"]
    #[inline(always)]
    pub fn pwr_mem_base(&mut self) -> crate::FieldWriter<'_, APB_MEM_SEL_SPEC, 16, u16> {
        <crate::FieldWriter<'_, APB_MEM_SEL_SPEC, 16, u16>>::new(self, 4)
    }
}
#[doc = "`APB_MEM_SEL` register"]
pub struct APB_MEM_SEL_SPEC;
unsafe impl crate::RegisterSpec for APB_MEM_SEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
