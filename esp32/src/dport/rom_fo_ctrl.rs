#[doc = "Register `ROM_FO_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ROM_FO_CTRL` writer"]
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
    pub fn pro_rom_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn app_rom_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:7"]
    #[inline(always)]
    pub fn share_rom_fo(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 0x3f) as u8)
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
    pub fn pro_rom_fo(&mut self) -> crate::BitWriter<'_, ROM_FO_CTRL_SPEC> {
        <crate::BitWriter<'_, ROM_FO_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn app_rom_fo(&mut self) -> crate::BitWriter<'_, ROM_FO_CTRL_SPEC> {
        <crate::BitWriter<'_, ROM_FO_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:7"]
    #[inline(always)]
    pub fn share_rom_fo(&mut self) -> crate::FieldWriter<'_, ROM_FO_CTRL_SPEC, 6> {
        <crate::FieldWriter<'_, ROM_FO_CTRL_SPEC, 6>>::new(self, 2)
    }
}
#[doc = "`ROM_FO_CTRL` register"]
pub struct ROM_FO_CTRL_SPEC;
unsafe impl crate::RegisterSpec for ROM_FO_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x03;
}
