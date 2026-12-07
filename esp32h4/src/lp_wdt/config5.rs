#[doc = "Register `CONFIG5` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONFIG5` writer"]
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
    #[doc = "Bits 0:7 - need_des"]
    #[inline(always)]
    pub fn wdt_chip_reset_target(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8 - need_des"]
    #[inline(always)]
    pub fn wdt_chip_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 9:17 - need_des"]
    #[inline(always)]
    pub fn wdt_chip_reset_key(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 9) & 0x01ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - need_des"]
    #[inline(always)]
    pub fn wdt_chip_reset_target(&mut self) -> crate::FieldWriter<'_, CONFIG5_SPEC, 8> {
        <crate::FieldWriter<'_, CONFIG5_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 8 - need_des"]
    #[inline(always)]
    pub fn wdt_chip_reset_en(&mut self) -> crate::BitWriter<'_, CONFIG5_SPEC> {
        <crate::BitWriter<'_, CONFIG5_SPEC>>::new(self, 8)
    }
    #[doc = "Bits 9:17 - need_des"]
    #[inline(always)]
    pub fn wdt_chip_reset_key(&mut self) -> crate::FieldWriter<'_, CONFIG5_SPEC, 9, u16> {
        <crate::FieldWriter<'_, CONFIG5_SPEC, 9, u16>>::new(self, 9)
    }
}
#[doc = "`CONFIG5` register"]
pub struct CONFIG5_SPEC;
unsafe impl crate::RegisterSpec for CONFIG5_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xff;
}
