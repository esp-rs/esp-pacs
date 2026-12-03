#[doc = "Register `FLASH_SUS_CMD` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FLASH_SUS_CMD` writer"]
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
    pub fn flash_per(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn flash_pes(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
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
    pub fn flash_per(&mut self) -> crate::BitWriter<'_, FLASH_SUS_CMD_SPEC> {
        <crate::BitWriter<'_, FLASH_SUS_CMD_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn flash_pes(&mut self) -> crate::BitWriter<'_, FLASH_SUS_CMD_SPEC> {
        <crate::BitWriter<'_, FLASH_SUS_CMD_SPEC>>::new(self, 1)
    }
}
#[doc = "`FLASH_SUS_CMD` register"]
pub struct FLASH_SUS_CMD_SPEC;
unsafe impl crate::RegisterSpec for FLASH_SUS_CMD_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
