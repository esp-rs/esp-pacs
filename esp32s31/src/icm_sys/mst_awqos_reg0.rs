#[doc = "Register `MST_AWQOS_REG0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MST_AWQOS_REG0` writer"]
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
    pub fn reg_cpu_awqos(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn reg_cache_awqos(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn reg_dma2d_awqos(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15"]
    #[inline(always)]
    pub fn reg_pdma_int_awqos(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gmac_awqos(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:23"]
    #[inline(always)]
    pub fn reg_axi_sdmmc_int_awqos(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0x0f) as u8)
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
    pub fn reg_cpu_awqos(&mut self) -> crate::FieldWriter<'_, MST_AWQOS_REG0_SPEC, 4> {
        <crate::FieldWriter<'_, MST_AWQOS_REG0_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn reg_cache_awqos(&mut self) -> crate::FieldWriter<'_, MST_AWQOS_REG0_SPEC, 4> {
        <crate::FieldWriter<'_, MST_AWQOS_REG0_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn reg_dma2d_awqos(&mut self) -> crate::FieldWriter<'_, MST_AWQOS_REG0_SPEC, 4> {
        <crate::FieldWriter<'_, MST_AWQOS_REG0_SPEC, 4>>::new(self, 8)
    }
    #[doc = "Bits 12:15"]
    #[inline(always)]
    pub fn reg_pdma_int_awqos(&mut self) -> crate::FieldWriter<'_, MST_AWQOS_REG0_SPEC, 4> {
        <crate::FieldWriter<'_, MST_AWQOS_REG0_SPEC, 4>>::new(self, 12)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn reg_gmac_awqos(&mut self) -> crate::FieldWriter<'_, MST_AWQOS_REG0_SPEC, 4> {
        <crate::FieldWriter<'_, MST_AWQOS_REG0_SPEC, 4>>::new(self, 16)
    }
    #[doc = "Bits 20:23"]
    #[inline(always)]
    pub fn reg_axi_sdmmc_int_awqos(&mut self) -> crate::FieldWriter<'_, MST_AWQOS_REG0_SPEC, 4> {
        <crate::FieldWriter<'_, MST_AWQOS_REG0_SPEC, 4>>::new(self, 20)
    }
}
#[doc = "`MST_AWQOS_REG0` register"]
pub struct MST_AWQOS_REG0_SPEC;
unsafe impl crate::RegisterSpec for MST_AWQOS_REG0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
