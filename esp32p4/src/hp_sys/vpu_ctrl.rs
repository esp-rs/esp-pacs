#[doc = "Register `VPU_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `VPU_CTRL` writer"]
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
    #[doc = "Bit 0 - N/A"]
    #[inline(always)]
    pub fn ppa_lslp_mem_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - N/A"]
    #[inline(always)]
    pub fn jpeg_sdslp_mem_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - N/A"]
    #[inline(always)]
    pub fn jpeg_lslp_mem_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - N/A"]
    #[inline(always)]
    pub fn jpeg_dslp_mem_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - N/A"]
    #[inline(always)]
    pub fn dma2d_lslp_mem_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - N/A"]
    #[inline(always)]
    pub fn ppa_lslp_mem_pd(&mut self) -> crate::BitWriter<'_, VPU_CTRL_SPEC> {
        <crate::BitWriter<'_, VPU_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - N/A"]
    #[inline(always)]
    pub fn jpeg_sdslp_mem_pd(&mut self) -> crate::BitWriter<'_, VPU_CTRL_SPEC> {
        <crate::BitWriter<'_, VPU_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - N/A"]
    #[inline(always)]
    pub fn jpeg_lslp_mem_pd(&mut self) -> crate::BitWriter<'_, VPU_CTRL_SPEC> {
        <crate::BitWriter<'_, VPU_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - N/A"]
    #[inline(always)]
    pub fn jpeg_dslp_mem_pd(&mut self) -> crate::BitWriter<'_, VPU_CTRL_SPEC> {
        <crate::BitWriter<'_, VPU_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - N/A"]
    #[inline(always)]
    pub fn dma2d_lslp_mem_pd(&mut self) -> crate::BitWriter<'_, VPU_CTRL_SPEC> {
        <crate::BitWriter<'_, VPU_CTRL_SPEC>>::new(self, 4)
    }
}
#[doc = "`VPU_CTRL` register"]
pub struct VPU_CTRL_SPEC;
unsafe impl crate::RegisterSpec for VPU_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
