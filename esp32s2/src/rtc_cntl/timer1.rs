#[doc = "Register `TIMER1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TIMER1` writer"]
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
    #[doc = "Bit 0 - Enables CPU stalling."]
    #[inline(always)]
    pub fn cpu_stall_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:5 - Sets the CPU stall waiting cycle (using the RTC fast clock)."]
    #[inline(always)]
    pub fn cpu_stall_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 0x1f) as u8)
    }
    #[doc = "Bits 6:13 - Sets the 8 MHz clock waiting (using the RTC slow clock)."]
    #[inline(always)]
    pub fn ck8m_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0xff) as u8)
    }
    #[doc = "Bits 14:23 - Sets the XTAL waiting cycle (using the RTC slow clock)."]
    #[inline(always)]
    pub fn xtl_buf_wait(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 14) & 0x03ff) as u16)
    }
    #[doc = "Bits 24:31 - Sets the PLL waiting cycle (using the RTC slow clock)."]
    #[inline(always)]
    pub fn pll_buf_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Enables CPU stalling."]
    #[inline(always)]
    pub fn cpu_stall_en(&mut self) -> crate::BitWriter<'_, TIMER1_SPEC> {
        <crate::BitWriter<'_, TIMER1_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:5 - Sets the CPU stall waiting cycle (using the RTC fast clock)."]
    #[inline(always)]
    pub fn cpu_stall_wait(&mut self) -> crate::FieldWriter<'_, TIMER1_SPEC, 5> {
        <crate::FieldWriter<'_, TIMER1_SPEC, 5>>::new(self, 1)
    }
    #[doc = "Bits 6:13 - Sets the 8 MHz clock waiting (using the RTC slow clock)."]
    #[inline(always)]
    pub fn ck8m_wait(&mut self) -> crate::FieldWriter<'_, TIMER1_SPEC, 8> {
        <crate::FieldWriter<'_, TIMER1_SPEC, 8>>::new(self, 6)
    }
    #[doc = "Bits 14:23 - Sets the XTAL waiting cycle (using the RTC slow clock)."]
    #[inline(always)]
    pub fn xtl_buf_wait(&mut self) -> crate::FieldWriter<'_, TIMER1_SPEC, 10, u16> {
        <crate::FieldWriter<'_, TIMER1_SPEC, 10, u16>>::new(self, 14)
    }
    #[doc = "Bits 24:31 - Sets the PLL waiting cycle (using the RTC slow clock)."]
    #[inline(always)]
    pub fn pll_buf_wait(&mut self) -> crate::FieldWriter<'_, TIMER1_SPEC, 8> {
        <crate::FieldWriter<'_, TIMER1_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`TIMER1` register"]
pub struct TIMER1_SPEC;
unsafe impl crate::RegisterSpec for TIMER1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x2814_0403;
}
