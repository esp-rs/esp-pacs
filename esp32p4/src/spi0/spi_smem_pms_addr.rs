#[doc = "Register `SPI_SMEM_PMS%s_ADDR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SPI_SMEM_PMS%s_ADDR` writer"]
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
    #[doc = "Bits 0:26 - SPI1 external RAM PMS section %s start address value"]
    #[inline(always)]
    pub fn s(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x07ff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:26 - SPI1 external RAM PMS section %s start address value"]
    #[inline(always)]
    pub fn s(&mut self) -> crate::FieldWriter<'_, SPI_SMEM_PMS_ADDR_SPEC, 27, u32> {
        <crate::FieldWriter<'_, SPI_SMEM_PMS_ADDR_SPEC, 27, u32>>::new(self, 0)
    }
}
#[doc = "`SPI_SMEM_PMS%s_ADDR` register"]
pub struct SPI_SMEM_PMS_ADDR_SPEC;
unsafe impl crate::RegisterSpec for SPI_SMEM_PMS_ADDR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
