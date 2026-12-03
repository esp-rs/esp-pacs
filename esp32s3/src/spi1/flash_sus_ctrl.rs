#[doc = "Register `FLASH_SUS_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FLASH_SUS_CTRL` writer"]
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
    #[doc = "Bit 0 - Set this bit to enable auto-suspend function."]
    #[inline(always)]
    pub fn flash_pes_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:8 - Program/Erase resume command value."]
    #[inline(always)]
    pub fn flash_per_command(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 0xff) as u8)
    }
    #[doc = "Bits 9:16 - Program/Erase suspend command value."]
    #[inline(always)]
    pub fn flash_pes_command(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to enable auto-suspend function."]
    #[inline(always)]
    pub fn flash_pes_en(&mut self) -> crate::BitWriter<'_, FLASH_SUS_CTRL_SPEC> {
        <crate::BitWriter<'_, FLASH_SUS_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:8 - Program/Erase resume command value."]
    #[inline(always)]
    pub fn flash_per_command(&mut self) -> crate::FieldWriter<'_, FLASH_SUS_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, FLASH_SUS_CTRL_SPEC, 8>>::new(self, 1)
    }
    #[doc = "Bits 9:16 - Program/Erase suspend command value."]
    #[inline(always)]
    pub fn flash_pes_command(&mut self) -> crate::FieldWriter<'_, FLASH_SUS_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, FLASH_SUS_CTRL_SPEC, 8>>::new(self, 9)
    }
}
#[doc = "`FLASH_SUS_CTRL` register"]
pub struct FLASH_SUS_CTRL_SPEC;
unsafe impl crate::RegisterSpec for FLASH_SUS_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xeaf4;
}
