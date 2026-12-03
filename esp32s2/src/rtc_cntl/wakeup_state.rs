#[doc = "Register `WAKEUP_STATE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `WAKEUP_STATE` writer"]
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
    #[doc = "Bits 15:31 - Enables the wakeup bitmap."]
    #[inline(always)]
    pub fn wakeup_ena(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 15) & 0x0001_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 15:31 - Enables the wakeup bitmap."]
    #[inline(always)]
    pub fn wakeup_ena(&mut self) -> crate::FieldWriter<'_, WAKEUP_STATE_SPEC, 17, u32> {
        <crate::FieldWriter<'_, WAKEUP_STATE_SPEC, 17, u32>>::new(self, 15)
    }
}
#[doc = "`WAKEUP_STATE` register"]
pub struct WAKEUP_STATE_SPEC;
unsafe impl crate::RegisterSpec for WAKEUP_STATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0006_0000;
}
