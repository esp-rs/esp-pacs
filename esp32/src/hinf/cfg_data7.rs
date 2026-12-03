#[doc = "Register `CFG_DATA7` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CFG_DATA7` writer"]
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
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn pin_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn chip_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn sdio_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn sdio_ioready0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn pin_state(&mut self) -> crate::FieldWriter<'_, CFG_DATA7_SPEC, 8> {
        <crate::FieldWriter<'_, CFG_DATA7_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn chip_state(&mut self) -> crate::FieldWriter<'_, CFG_DATA7_SPEC, 8> {
        <crate::FieldWriter<'_, CFG_DATA7_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn sdio_rst(&mut self) -> crate::BitWriter<'_, CFG_DATA7_SPEC> {
        <crate::BitWriter<'_, CFG_DATA7_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn sdio_ioready0(&mut self) -> crate::BitWriter<'_, CFG_DATA7_SPEC> {
        <crate::BitWriter<'_, CFG_DATA7_SPEC>>::new(self, 17)
    }
}
#[doc = "`CFG_DATA7` register"]
pub struct CFG_DATA7_SPEC;
unsafe impl crate::RegisterSpec for CFG_DATA7_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0002_0000;
}
