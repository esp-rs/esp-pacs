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
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn flash_per_wait_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn flash_pes_wait_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn pes_per_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn flash_pes_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:21"]
    #[inline(always)]
    pub fn pesr_end_msk(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 6) & 0xffff) as u16)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn rd_sus_2b(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn per_end_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn pes_end_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bits 25:31"]
    #[inline(always)]
    pub fn sus_timeout_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 0x7f) as u8)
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
    pub fn flash_per(&mut self) -> crate::BitWriter<'_, FLASH_SUS_CTRL_SPEC> {
        <crate::BitWriter<'_, FLASH_SUS_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn flash_pes(&mut self) -> crate::BitWriter<'_, FLASH_SUS_CTRL_SPEC> {
        <crate::BitWriter<'_, FLASH_SUS_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn flash_per_wait_en(&mut self) -> crate::BitWriter<'_, FLASH_SUS_CTRL_SPEC> {
        <crate::BitWriter<'_, FLASH_SUS_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn flash_pes_wait_en(&mut self) -> crate::BitWriter<'_, FLASH_SUS_CTRL_SPEC> {
        <crate::BitWriter<'_, FLASH_SUS_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn pes_per_en(&mut self) -> crate::BitWriter<'_, FLASH_SUS_CTRL_SPEC> {
        <crate::BitWriter<'_, FLASH_SUS_CTRL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn flash_pes_en(&mut self) -> crate::BitWriter<'_, FLASH_SUS_CTRL_SPEC> {
        <crate::BitWriter<'_, FLASH_SUS_CTRL_SPEC>>::new(self, 5)
    }
    #[doc = "Bits 6:21"]
    #[inline(always)]
    pub fn pesr_end_msk(&mut self) -> crate::FieldWriter<'_, FLASH_SUS_CTRL_SPEC, 16, u16> {
        <crate::FieldWriter<'_, FLASH_SUS_CTRL_SPEC, 16, u16>>::new(self, 6)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn rd_sus_2b(&mut self) -> crate::BitWriter<'_, FLASH_SUS_CTRL_SPEC> {
        <crate::BitWriter<'_, FLASH_SUS_CTRL_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn per_end_en(&mut self) -> crate::BitWriter<'_, FLASH_SUS_CTRL_SPEC> {
        <crate::BitWriter<'_, FLASH_SUS_CTRL_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn pes_end_en(&mut self) -> crate::BitWriter<'_, FLASH_SUS_CTRL_SPEC> {
        <crate::BitWriter<'_, FLASH_SUS_CTRL_SPEC>>::new(self, 24)
    }
    #[doc = "Bits 25:31"]
    #[inline(always)]
    pub fn sus_timeout_cnt(&mut self) -> crate::FieldWriter<'_, FLASH_SUS_CTRL_SPEC, 7> {
        <crate::FieldWriter<'_, FLASH_SUS_CTRL_SPEC, 7>>::new(self, 25)
    }
}
#[doc = "`FLASH_SUS_CTRL` register"]
pub struct FLASH_SUS_CTRL_SPEC;
unsafe impl crate::RegisterSpec for FLASH_SUS_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0800_2000;
}
