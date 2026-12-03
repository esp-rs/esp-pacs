#[doc = "Register `DIG_PAD_HOLD` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DIG_PAD_HOLD` writer"]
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
    #[doc = "Bits 0:31 - Set GPIO 21 to GPIO 45 to hold. (See bitmap to locate any GPIO)."]
    #[inline(always)]
    pub fn dig_pad_hold(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - Set GPIO 21 to GPIO 45 to hold. (See bitmap to locate any GPIO)."]
    #[inline(always)]
    pub fn dig_pad_hold(&mut self) -> crate::FieldWriter<'_, DIG_PAD_HOLD_SPEC, 32, u32> {
        <crate::FieldWriter<'_, DIG_PAD_HOLD_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`DIG_PAD_HOLD` register"]
pub struct DIG_PAD_HOLD_SPEC;
unsafe impl crate::RegisterSpec for DIG_PAD_HOLD_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
