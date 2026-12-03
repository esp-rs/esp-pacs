#[doc = "Register `TAR1_HIGH` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TAR1_HIGH` writer"]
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
    #[doc = "Bits 0:15 - Configures the higher 16 bits of the trigger threshold for the RTC timer compare1"]
    #[inline(always)]
    pub fn main_timer_tar_high1(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - Configures the higher 16 bits of the trigger threshold for the RTC timer compare1"]
    #[inline(always)]
    pub fn main_timer_tar_high1(&mut self) -> crate::FieldWriter<'_, TAR1_HIGH_SPEC, 16, u16> {
        <crate::FieldWriter<'_, TAR1_HIGH_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bit 31 - Configure this bit to enable the timer compare1 alarm.\\\\0: Disable \\\\1: Enable"]
    #[inline(always)]
    pub fn main_timer_tar_en1(&mut self) -> crate::BitWriter<'_, TAR1_HIGH_SPEC> {
        <crate::BitWriter<'_, TAR1_HIGH_SPEC>>::new(self, 31)
    }
}
#[doc = "`TAR1_HIGH` register"]
pub struct TAR1_HIGH_SPEC;
unsafe impl crate::RegisterSpec for TAR1_HIGH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
