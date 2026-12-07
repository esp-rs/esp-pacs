#[doc = "Register `DPI_LP_CMD_TIM` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DPI_LP_CMD_TIM` writer"]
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
    #[doc = "Bits 0:7 - NA"]
    #[inline(always)]
    pub fn invact_lpcmd_time(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - NA"]
    #[inline(always)]
    pub fn outvact_lpcmd_time(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - NA"]
    #[inline(always)]
    pub fn invact_lpcmd_time(&mut self) -> crate::FieldWriter<'_, DPI_LP_CMD_TIM_SPEC, 8> {
        <crate::FieldWriter<'_, DPI_LP_CMD_TIM_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 16:23 - NA"]
    #[inline(always)]
    pub fn outvact_lpcmd_time(&mut self) -> crate::FieldWriter<'_, DPI_LP_CMD_TIM_SPEC, 8> {
        <crate::FieldWriter<'_, DPI_LP_CMD_TIM_SPEC, 8>>::new(self, 16)
    }
}
#[doc = "`DPI_LP_CMD_TIM` register"]
pub struct DPI_LP_CMD_TIM_SPEC;
unsafe impl crate::RegisterSpec for DPI_LP_CMD_TIM_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
