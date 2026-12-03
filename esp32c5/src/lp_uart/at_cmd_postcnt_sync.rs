#[doc = "Register `AT_CMD_POSTCNT_SYNC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AT_CMD_POSTCNT_SYNC` writer"]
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
    #[doc = "Bits 0:15 - Configures the interval between the last AT_CMD and subsequent data.\\\\Measurement unit: bit time (the time to transmit 1 bit)."]
    #[inline(always)]
    pub fn post_idle_num(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 0:15 - Configures the interval between the last AT_CMD and subsequent data.\\\\Measurement unit: bit time (the time to transmit 1 bit)."]
    #[inline(always)]
    pub fn post_idle_num(&mut self) -> crate::FieldWriter<'_, AT_CMD_POSTCNT_SYNC_SPEC, 16, u16> {
        <crate::FieldWriter<'_, AT_CMD_POSTCNT_SYNC_SPEC, 16, u16>>::new(self, 0)
    }
}
#[doc = "`AT_CMD_POSTCNT_SYNC` register"]
pub struct AT_CMD_POSTCNT_SYNC_SPEC;
unsafe impl crate::RegisterSpec for AT_CMD_POSTCNT_SYNC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0901;
}
