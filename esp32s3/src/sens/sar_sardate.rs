#[doc = "Register `SAR_SARDATE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_SARDATE` writer"]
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
    #[doc = "Bits 0:27 - version"]
    #[inline(always)]
    pub fn sar_date(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0fff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:27 - version"]
    #[inline(always)]
    pub fn sar_date(&mut self) -> crate::FieldWriter<'_, SAR_SARDATE_SPEC, 28, u32> {
        <crate::FieldWriter<'_, SAR_SARDATE_SPEC, 28, u32>>::new(self, 0)
    }
}
#[doc = "`SAR_SARDATE` register"]
pub struct SAR_SARDATE_SPEC;
unsafe impl crate::RegisterSpec for SAR_SARDATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0210_1180;
}
