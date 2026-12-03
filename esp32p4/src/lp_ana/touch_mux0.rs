#[doc = "Register `TOUCH_MUX0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TOUCH_MUX0` writer"]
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
    #[doc = "Bits 8:9 - need_des"]
    #[inline(always)]
    pub fn touch_data_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - need_des"]
    #[inline(always)]
    pub fn touch_freq_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:26 - need_des"]
    #[inline(always)]
    pub fn touch_bufsel(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 12) & 0x7fff) as u16)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn touch_done_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn touch_done_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn touch_fsm_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn touch_start_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn touch_start_force(&self) -> crate::BitReader {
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
    #[doc = "Bits 8:9 - need_des"]
    #[inline(always)]
    pub fn touch_data_sel(&mut self) -> crate::FieldWriter<'_, TOUCH_MUX0_SPEC, 2> {
        <crate::FieldWriter<'_, TOUCH_MUX0_SPEC, 2>>::new(self, 8)
    }
    #[doc = "Bits 10:11 - need_des"]
    #[inline(always)]
    pub fn touch_freq_sel(&mut self) -> crate::FieldWriter<'_, TOUCH_MUX0_SPEC, 2> {
        <crate::FieldWriter<'_, TOUCH_MUX0_SPEC, 2>>::new(self, 10)
    }
    #[doc = "Bits 12:26 - need_des"]
    #[inline(always)]
    pub fn touch_bufsel(&mut self) -> crate::FieldWriter<'_, TOUCH_MUX0_SPEC, 15, u16> {
        <crate::FieldWriter<'_, TOUCH_MUX0_SPEC, 15, u16>>::new(self, 12)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn touch_done_en(&mut self) -> crate::BitWriter<'_, TOUCH_MUX0_SPEC> {
        <crate::BitWriter<'_, TOUCH_MUX0_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn touch_done_force(&mut self) -> crate::BitWriter<'_, TOUCH_MUX0_SPEC> {
        <crate::BitWriter<'_, TOUCH_MUX0_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn touch_fsm_en(&mut self) -> crate::BitWriter<'_, TOUCH_MUX0_SPEC> {
        <crate::BitWriter<'_, TOUCH_MUX0_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn touch_start_en(&mut self) -> crate::BitWriter<'_, TOUCH_MUX0_SPEC> {
        <crate::BitWriter<'_, TOUCH_MUX0_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn touch_start_force(&mut self) -> crate::BitWriter<'_, TOUCH_MUX0_SPEC> {
        <crate::BitWriter<'_, TOUCH_MUX0_SPEC>>::new(self, 31)
    }
}
#[doc = "`TOUCH_MUX0` register"]
pub struct TOUCH_MUX0_SPEC;
unsafe impl crate::RegisterSpec for TOUCH_MUX0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x2000_0000;
}
