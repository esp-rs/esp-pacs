#[doc = "Register `PMS_CONSTRAIN_1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PMS_CONSTRAIN_1` writer"]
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
    #[doc = "Bits 0:1 - spi2's permission(store,load) in data region0 of SRAM"]
    #[inline(always)]
    pub fn dma_apbperi_spi2_pms_constrain_sram_pms_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - spi2's permission(store,load) in data region1 of SRAM"]
    #[inline(always)]
    pub fn dma_apbperi_spi2_pms_constrain_sram_pms_1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - spi2's permission(store,load) in data region2 of SRAM"]
    #[inline(always)]
    pub fn dma_apbperi_spi2_pms_constrain_sram_pms_2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - spi2's permission(store,load) in data region3 of SRAM"]
    #[inline(always)]
    pub fn dma_apbperi_spi2_pms_constrain_sram_pms_3(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - spi2's permission(store,load) in dcache data sram block0"]
    #[inline(always)]
    pub fn dma_apbperi_spi2_pms_constrain_sram_cachedataarray_pms_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - spi2's permission(store,load) in dcache data sram block1"]
    #[inline(always)]
    pub fn dma_apbperi_spi2_pms_constrain_sram_cachedataarray_pms_1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - spi2's permission(store,load) in data region0 of SRAM"]
    #[inline(always)]
    pub fn dma_apbperi_spi2_pms_constrain_sram_pms_0(
        &mut self,
    ) -> crate::FieldWriter<'_, PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - spi2's permission(store,load) in data region1 of SRAM"]
    #[inline(always)]
    pub fn dma_apbperi_spi2_pms_constrain_sram_pms_1(
        &mut self,
    ) -> crate::FieldWriter<'_, PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bits 4:5 - spi2's permission(store,load) in data region2 of SRAM"]
    #[inline(always)]
    pub fn dma_apbperi_spi2_pms_constrain_sram_pms_2(
        &mut self,
    ) -> crate::FieldWriter<'_, PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bits 6:7 - spi2's permission(store,load) in data region3 of SRAM"]
    #[inline(always)]
    pub fn dma_apbperi_spi2_pms_constrain_sram_pms_3(
        &mut self,
    ) -> crate::FieldWriter<'_, PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bits 8:9 - spi2's permission(store,load) in dcache data sram block0"]
    #[inline(always)]
    pub fn dma_apbperi_spi2_pms_constrain_sram_cachedataarray_pms_0(
        &mut self,
    ) -> crate::FieldWriter<'_, PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 8)
    }
    #[doc = "Bits 10:11 - spi2's permission(store,load) in dcache data sram block1"]
    #[inline(always)]
    pub fn dma_apbperi_spi2_pms_constrain_sram_cachedataarray_pms_1(
        &mut self,
    ) -> crate::FieldWriter<'_, PMS_CONSTRAIN_1_SPEC, 2> {
        <crate::FieldWriter<'_, PMS_CONSTRAIN_1_SPEC, 2>>::new(self, 10)
    }
}
#[doc = "`PMS_CONSTRAIN_1` register"]
pub struct PMS_CONSTRAIN_1_SPEC;
unsafe impl crate::RegisterSpec for PMS_CONSTRAIN_1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0fff;
}
