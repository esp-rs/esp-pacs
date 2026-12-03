#[doc = "Register `BOD_MODE0_CNTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BOD_MODE0_CNTL` writer"]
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
    #[doc = "Bit 6 - enable suspend spi when brownout interrupt or not 1:enable 0:disable"]
    #[inline(always)]
    pub fn bod_mode0_close_flash_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - enable power down RF when brownout interrupt or not 1:enable 0:disable"]
    #[inline(always)]
    pub fn bod_mode0_pd_rf_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:17 - set the undervoltage hold time for triggering brownout interrupt"]
    #[inline(always)]
    pub fn bod_mode0_intr_wait(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 8) & 0x03ff) as u16)
    }
    #[doc = "Bits 18:27 - set the undervoltage hold time for triggering brownout reset"]
    #[inline(always)]
    pub fn bod_mode0_reset_wait(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 18) & 0x03ff) as u16)
    }
    #[doc = "Bit 28 - clear brownout count or not 1: clear 0: no operation"]
    #[inline(always)]
    pub fn bod_mode0_cnt_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - enable brownout interrupt or not 1: enable 0: disable"]
    #[inline(always)]
    pub fn bod_mode0_intr_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - select brownout reset level 1: system reset 0: chip reset"]
    #[inline(always)]
    pub fn bod_mode0_reset_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - enable brownout reset or not 1: enable 0: disable"]
    #[inline(always)]
    pub fn bod_mode0_reset_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 6 - enable suspend spi when brownout interrupt or not 1:enable 0:disable"]
    #[inline(always)]
    pub fn bod_mode0_close_flash_ena(&mut self) -> crate::BitWriter<'_, BOD_MODE0_CNTL_SPEC> {
        <crate::BitWriter<'_, BOD_MODE0_CNTL_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - enable power down RF when brownout interrupt or not 1:enable 0:disable"]
    #[inline(always)]
    pub fn bod_mode0_pd_rf_ena(&mut self) -> crate::BitWriter<'_, BOD_MODE0_CNTL_SPEC> {
        <crate::BitWriter<'_, BOD_MODE0_CNTL_SPEC>>::new(self, 7)
    }
    #[doc = "Bits 8:17 - set the undervoltage hold time for triggering brownout interrupt"]
    #[inline(always)]
    pub fn bod_mode0_intr_wait(&mut self) -> crate::FieldWriter<'_, BOD_MODE0_CNTL_SPEC, 10, u16> {
        <crate::FieldWriter<'_, BOD_MODE0_CNTL_SPEC, 10, u16>>::new(self, 8)
    }
    #[doc = "Bits 18:27 - set the undervoltage hold time for triggering brownout reset"]
    #[inline(always)]
    pub fn bod_mode0_reset_wait(&mut self) -> crate::FieldWriter<'_, BOD_MODE0_CNTL_SPEC, 10, u16> {
        <crate::FieldWriter<'_, BOD_MODE0_CNTL_SPEC, 10, u16>>::new(self, 18)
    }
    #[doc = "Bit 28 - clear brownout count or not 1: clear 0: no operation"]
    #[inline(always)]
    pub fn bod_mode0_cnt_clr(&mut self) -> crate::BitWriter<'_, BOD_MODE0_CNTL_SPEC> {
        <crate::BitWriter<'_, BOD_MODE0_CNTL_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - enable brownout interrupt or not 1: enable 0: disable"]
    #[inline(always)]
    pub fn bod_mode0_intr_ena(&mut self) -> crate::BitWriter<'_, BOD_MODE0_CNTL_SPEC> {
        <crate::BitWriter<'_, BOD_MODE0_CNTL_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - select brownout reset level 1: system reset 0: chip reset"]
    #[inline(always)]
    pub fn bod_mode0_reset_sel(&mut self) -> crate::BitWriter<'_, BOD_MODE0_CNTL_SPEC> {
        <crate::BitWriter<'_, BOD_MODE0_CNTL_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - enable brownout reset or not 1: enable 0: disable"]
    #[inline(always)]
    pub fn bod_mode0_reset_ena(&mut self) -> crate::BitWriter<'_, BOD_MODE0_CNTL_SPEC> {
        <crate::BitWriter<'_, BOD_MODE0_CNTL_SPEC>>::new(self, 31)
    }
}
#[doc = "`BOD_MODE0_CNTL` register"]
pub struct BOD_MODE0_CNTL_SPEC;
unsafe impl crate::RegisterSpec for BOD_MODE0_CNTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0ffc_0100;
}
