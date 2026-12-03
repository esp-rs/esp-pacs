#[doc = "Register `SUS_STATUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SUS_STATUS` writer"]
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
    pub fn flash_sus(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn wait_pesr_cmd_2b(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn flash_hpm_dly_128(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn flash_res_dly_128(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn flash_dp_dly_128(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn flash_per_dly_128(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn flash_pes_dly_128(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn spi0_lock_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn flash_pesr_cmd_2b(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn flash_per_command(&self) -> crate::FieldReader<u16> {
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
    pub fn flash_sus(&mut self) -> crate::BitWriter<'_, SUS_STATUS_SPEC> {
        <crate::BitWriter<'_, SUS_STATUS_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn wait_pesr_cmd_2b(&mut self) -> crate::BitWriter<'_, SUS_STATUS_SPEC> {
        <crate::BitWriter<'_, SUS_STATUS_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn flash_hpm_dly_128(&mut self) -> crate::BitWriter<'_, SUS_STATUS_SPEC> {
        <crate::BitWriter<'_, SUS_STATUS_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn flash_res_dly_128(&mut self) -> crate::BitWriter<'_, SUS_STATUS_SPEC> {
        <crate::BitWriter<'_, SUS_STATUS_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn flash_dp_dly_128(&mut self) -> crate::BitWriter<'_, SUS_STATUS_SPEC> {
        <crate::BitWriter<'_, SUS_STATUS_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn flash_per_dly_128(&mut self) -> crate::BitWriter<'_, SUS_STATUS_SPEC> {
        <crate::BitWriter<'_, SUS_STATUS_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn flash_pes_dly_128(&mut self) -> crate::BitWriter<'_, SUS_STATUS_SPEC> {
        <crate::BitWriter<'_, SUS_STATUS_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn spi0_lock_en(&mut self) -> crate::BitWriter<'_, SUS_STATUS_SPEC> {
        <crate::BitWriter<'_, SUS_STATUS_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn flash_pesr_cmd_2b(&mut self) -> crate::BitWriter<'_, SUS_STATUS_SPEC> {
        <crate::BitWriter<'_, SUS_STATUS_SPEC>>::new(self, 15)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn flash_per_command(&mut self) -> crate::FieldWriter<'_, SUS_STATUS_SPEC, 16, u16> {
        <crate::FieldWriter<'_, SUS_STATUS_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`SUS_STATUS` register"]
pub struct SUS_STATUS_SPEC;
unsafe impl crate::RegisterSpec for SUS_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x7a7a_0000;
}
