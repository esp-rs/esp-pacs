#[doc = "Register `AT_CMD_POSTCNT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AT_CMD_POSTCNT` writer"]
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
    #[doc = "Bits 0:23 - This register is used to configure the duration time between the last at_cmd and the next data. when the duration is less than this register value it will not take the previous data as at_cmd char."]
    #[inline(always)]
    pub fn post_idle_num(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x00ff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:23 - This register is used to configure the duration time between the last at_cmd and the next data. when the duration is less than this register value it will not take the previous data as at_cmd char."]
    #[inline(always)]
    pub fn post_idle_num(&mut self) -> crate::FieldWriter<'_, AT_CMD_POSTCNT_SPEC, 24, u32> {
        <crate::FieldWriter<'_, AT_CMD_POSTCNT_SPEC, 24, u32>>::new(self, 0)
    }
}
#[doc = "`AT_CMD_POSTCNT` register"]
pub struct AT_CMD_POSTCNT_SPEC;
unsafe impl crate::RegisterSpec for AT_CMD_POSTCNT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0018_6a00;
}
