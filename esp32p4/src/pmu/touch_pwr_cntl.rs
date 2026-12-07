#[doc = "Register `TOUCH_PWR_CNTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TOUCH_PWR_CNTL` writer"]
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
    #[doc = "Bits 5:13 - need_des"]
    #[inline(always)]
    pub fn touch_wait_cycles(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 5) & 0x01ff) as u16)
    }
    #[doc = "Bits 14:29 - need_des"]
    #[inline(always)]
    pub fn touch_sleep_cycles(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 14) & 0xffff) as u16)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn touch_force_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn touch_sleep_timer_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 5:13 - need_des"]
    #[inline(always)]
    pub fn touch_wait_cycles(&mut self) -> crate::FieldWriter<'_, TOUCH_PWR_CNTL_SPEC, 9, u16> {
        <crate::FieldWriter<'_, TOUCH_PWR_CNTL_SPEC, 9, u16>>::new(self, 5)
    }
    #[doc = "Bits 14:29 - need_des"]
    #[inline(always)]
    pub fn touch_sleep_cycles(&mut self) -> crate::FieldWriter<'_, TOUCH_PWR_CNTL_SPEC, 16, u16> {
        <crate::FieldWriter<'_, TOUCH_PWR_CNTL_SPEC, 16, u16>>::new(self, 14)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn touch_force_done(&mut self) -> crate::BitWriter<'_, TOUCH_PWR_CNTL_SPEC> {
        <crate::BitWriter<'_, TOUCH_PWR_CNTL_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn touch_sleep_timer_en(&mut self) -> crate::BitWriter<'_, TOUCH_PWR_CNTL_SPEC> {
        <crate::BitWriter<'_, TOUCH_PWR_CNTL_SPEC>>::new(self, 31)
    }
}
#[doc = "`TOUCH_PWR_CNTL` register"]
pub struct TOUCH_PWR_CNTL_SPEC;
unsafe impl crate::RegisterSpec for TOUCH_PWR_CNTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0019_0140;
}
