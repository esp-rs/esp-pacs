#[doc = "Register `AT_CMD_GAPTOUT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AT_CMD_GAPTOUT` writer"]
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
    #[doc = "Bits 0:23 - This register is used to configure the duration time between the at_cmd chars. when the duration time is less than this register value it will not take the datas as continous at_cmd chars."]
    #[inline(always)]
    pub fn rx_gap_tout(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:23 - This register is used to configure the duration time between the at_cmd chars. when the duration time is less than this register value it will not take the datas as continous at_cmd chars."]
    #[inline(always)]
    pub fn rx_gap_tout(&mut self) -> crate::FieldWriter<'_, AT_CMD_GAPTOUT_SPEC, 24, u32> {
        <crate::FieldWriter<'_, AT_CMD_GAPTOUT_SPEC, 24, u32>>::new(self, 0)
    }
}
#[doc = "`AT_CMD_GAPTOUT` register"]
pub struct AT_CMD_GAPTOUT_SPEC;
unsafe impl crate::RegisterSpec for AT_CMD_GAPTOUT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1e00;
}
