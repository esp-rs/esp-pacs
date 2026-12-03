#[doc = "Register `ICM_MST_ARB_PRIORITY` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ICM_MST_ARB_PRIORITY` writer"]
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
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn cpu_priority(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn cache_priority(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn dma2d_priority(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15"]
    #[inline(always)]
    pub fn gdma_mst1_priority(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn gdma_mst2_priority(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:23"]
    #[inline(always)]
    pub fn h264_m1_priority(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bits 24:27"]
    #[inline(always)]
    pub fn h264_m2_priority(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bits 28:31"]
    #[inline(always)]
    pub fn axi_pdma_priority(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn cpu_priority(&mut self) -> crate::FieldWriter<'_, ICM_MST_ARB_PRIORITY_SPEC, 4> {
        <crate::FieldWriter<'_, ICM_MST_ARB_PRIORITY_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn cache_priority(&mut self) -> crate::FieldWriter<'_, ICM_MST_ARB_PRIORITY_SPEC, 4> {
        <crate::FieldWriter<'_, ICM_MST_ARB_PRIORITY_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn dma2d_priority(&mut self) -> crate::FieldWriter<'_, ICM_MST_ARB_PRIORITY_SPEC, 4> {
        <crate::FieldWriter<'_, ICM_MST_ARB_PRIORITY_SPEC, 4>>::new(self, 8)
    }
    #[doc = "Bits 12:15"]
    #[inline(always)]
    pub fn gdma_mst1_priority(&mut self) -> crate::FieldWriter<'_, ICM_MST_ARB_PRIORITY_SPEC, 4> {
        <crate::FieldWriter<'_, ICM_MST_ARB_PRIORITY_SPEC, 4>>::new(self, 12)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn gdma_mst2_priority(&mut self) -> crate::FieldWriter<'_, ICM_MST_ARB_PRIORITY_SPEC, 4> {
        <crate::FieldWriter<'_, ICM_MST_ARB_PRIORITY_SPEC, 4>>::new(self, 16)
    }
    #[doc = "Bits 20:23"]
    #[inline(always)]
    pub fn h264_m1_priority(&mut self) -> crate::FieldWriter<'_, ICM_MST_ARB_PRIORITY_SPEC, 4> {
        <crate::FieldWriter<'_, ICM_MST_ARB_PRIORITY_SPEC, 4>>::new(self, 20)
    }
    #[doc = "Bits 24:27"]
    #[inline(always)]
    pub fn h264_m2_priority(&mut self) -> crate::FieldWriter<'_, ICM_MST_ARB_PRIORITY_SPEC, 4> {
        <crate::FieldWriter<'_, ICM_MST_ARB_PRIORITY_SPEC, 4>>::new(self, 24)
    }
    #[doc = "Bits 28:31"]
    #[inline(always)]
    pub fn axi_pdma_priority(&mut self) -> crate::FieldWriter<'_, ICM_MST_ARB_PRIORITY_SPEC, 4> {
        <crate::FieldWriter<'_, ICM_MST_ARB_PRIORITY_SPEC, 4>>::new(self, 28)
    }
}
#[doc = "`ICM_MST_ARB_PRIORITY` register"]
pub struct ICM_MST_ARB_PRIORITY_SPEC;
unsafe impl crate::RegisterSpec for ICM_MST_ARB_PRIORITY_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
