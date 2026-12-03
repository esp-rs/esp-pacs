#[doc = "Register `TIMESTAMP_PRESCALER` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TIMESTAMP_PRESCALER` writer"]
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
    #[doc = "Bits 0:15 - Configures the clock division number of timestamp counter."]
    #[inline(always)]
    pub fn ts_div_num(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 0:15 - Configures the clock division number of timestamp counter."]
    #[inline(always)]
    pub fn ts_div_num(&mut self) -> crate::FieldWriter<'_, TIMESTAMP_PRESCALER_SPEC, 16, u16> {
        <crate::FieldWriter<'_, TIMESTAMP_PRESCALER_SPEC, 16, u16>>::new(self, 0)
    }
}
#[doc = "`TIMESTAMP_PRESCALER` register"]
pub struct TIMESTAMP_PRESCALER_SPEC;
unsafe impl crate::RegisterSpec for TIMESTAMP_PRESCALER_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1f;
}
