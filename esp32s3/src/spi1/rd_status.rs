#[doc = "Register `RD_STATUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RD_STATUS` writer"]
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
    #[doc = "Bits 0:15 - The value is stored when set SPI_MEM_FLASH_RDSR bit and SPI_MEM_FLASH_RES bit."]
    #[inline(always)]
    pub fn status(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:23 - Mode bits in the flash fast read mode it is combined with SPI_MEM_FASTRD_MODE bit."]
    #[inline(always)]
    pub fn wb_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - The value is stored when set SPI_MEM_FLASH_RDSR bit and SPI_MEM_FLASH_RES bit."]
    #[inline(always)]
    pub fn status(&mut self) -> crate::FieldWriter<'_, RD_STATUS_SPEC, 16, u16> {
        <crate::FieldWriter<'_, RD_STATUS_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:23 - Mode bits in the flash fast read mode it is combined with SPI_MEM_FASTRD_MODE bit."]
    #[inline(always)]
    pub fn wb_mode(&mut self) -> crate::FieldWriter<'_, RD_STATUS_SPEC, 8> {
        <crate::FieldWriter<'_, RD_STATUS_SPEC, 8>>::new(self, 16)
    }
}
#[doc = "`RD_STATUS` register"]
pub struct RD_STATUS_SPEC;
unsafe impl crate::RegisterSpec for RD_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
