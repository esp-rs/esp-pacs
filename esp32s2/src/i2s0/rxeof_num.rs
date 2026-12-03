#[doc = "Register `RXEOF_NUM` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RXEOF_NUM` writer"]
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
    #[doc = "Bits 0:31 - The length of data to be received. It will trigger I2S_IN_SUC_EOF_INT."]
    #[inline(always)]
    pub fn rx_eof_num(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - The length of data to be received. It will trigger I2S_IN_SUC_EOF_INT."]
    #[inline(always)]
    pub fn rx_eof_num(&mut self) -> crate::FieldWriter<'_, RXEOF_NUM_SPEC, 32, u32> {
        <crate::FieldWriter<'_, RXEOF_NUM_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`RXEOF_NUM` register"]
pub struct RXEOF_NUM_SPEC;
unsafe impl crate::RegisterSpec for RXEOF_NUM_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x40;
}
