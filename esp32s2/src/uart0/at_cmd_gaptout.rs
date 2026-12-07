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
    #[doc = "Bits 0:15 - This register is used to configure the duration time between the AT_CMD characters. It will not take the data as continuous AT_CMD characters when the duration time is less than this register's value."]
    #[inline(always)]
    pub fn rx_gap_tout(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 0:15 - This register is used to configure the duration time between the AT_CMD characters. It will not take the data as continuous AT_CMD characters when the duration time is less than this register's value."]
    #[inline(always)]
    pub fn rx_gap_tout(&mut self) -> crate::FieldWriter<'_, AT_CMD_GAPTOUT_SPEC, 16, u16> {
        <crate::FieldWriter<'_, AT_CMD_GAPTOUT_SPEC, 16, u16>>::new(self, 0)
    }
}
#[doc = "`AT_CMD_GAPTOUT` register"]
pub struct AT_CMD_GAPTOUT_SPEC;
unsafe impl crate::RegisterSpec for AT_CMD_GAPTOUT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0b;
}
