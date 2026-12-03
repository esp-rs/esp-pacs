#[doc = "Register `FLASH_WAITI_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FLASH_WAITI_CTRL` writer"]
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
    pub fn waiti_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn waiti_dummy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn waiti_addr_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:4"]
    #[inline(always)]
    pub fn waiti_addr_cyclelen(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 3) as u8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn waiti_cmd_2b(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bits 10:15"]
    #[inline(always)]
    pub fn waiti_dummy_cyclelen(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 0x3f) as u8)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn waiti_cmd(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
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
    pub fn waiti_en(&mut self) -> crate::BitWriter<'_, FLASH_WAITI_CTRL_SPEC> {
        <crate::BitWriter<'_, FLASH_WAITI_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn waiti_dummy(&mut self) -> crate::BitWriter<'_, FLASH_WAITI_CTRL_SPEC> {
        <crate::BitWriter<'_, FLASH_WAITI_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn waiti_addr_en(&mut self) -> crate::BitWriter<'_, FLASH_WAITI_CTRL_SPEC> {
        <crate::BitWriter<'_, FLASH_WAITI_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 3:4"]
    #[inline(always)]
    pub fn waiti_addr_cyclelen(&mut self) -> crate::FieldWriter<'_, FLASH_WAITI_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, FLASH_WAITI_CTRL_SPEC, 2>>::new(self, 3)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn waiti_cmd_2b(&mut self) -> crate::BitWriter<'_, FLASH_WAITI_CTRL_SPEC> {
        <crate::BitWriter<'_, FLASH_WAITI_CTRL_SPEC>>::new(self, 9)
    }
    #[doc = "Bits 10:15"]
    #[inline(always)]
    pub fn waiti_dummy_cyclelen(&mut self) -> crate::FieldWriter<'_, FLASH_WAITI_CTRL_SPEC, 6> {
        <crate::FieldWriter<'_, FLASH_WAITI_CTRL_SPEC, 6>>::new(self, 10)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn waiti_cmd(&mut self) -> crate::FieldWriter<'_, FLASH_WAITI_CTRL_SPEC, 16, u16> {
        <crate::FieldWriter<'_, FLASH_WAITI_CTRL_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`FLASH_WAITI_CTRL` register"]
pub struct FLASH_WAITI_CTRL_SPEC;
unsafe impl crate::RegisterSpec for FLASH_WAITI_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0005_0001;
}
