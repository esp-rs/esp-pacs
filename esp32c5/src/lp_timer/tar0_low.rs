#[doc = "Register `TAR0_LOW` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TAR0_LOW` writer"]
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
    #[doc = "Bits 0:31 - Configures the lower 32 bits of the trigger threshold for the RTC timer compare0."]
    #[inline(always)]
    pub fn main_timer_tar_low0(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - Configures the lower 32 bits of the trigger threshold for the RTC timer compare0."]
    #[inline(always)]
    pub fn main_timer_tar_low0(&mut self) -> crate::FieldWriter<'_, TAR0_LOW_SPEC, 32, u32> {
        <crate::FieldWriter<'_, TAR0_LOW_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`TAR0_LOW` register"]
pub struct TAR0_LOW_SPEC;
unsafe impl crate::RegisterSpec for TAR0_LOW_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
