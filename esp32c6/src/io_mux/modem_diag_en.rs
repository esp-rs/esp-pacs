#[doc = "Register `MODEM_DIAG_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MODEM_DIAG_EN` writer"]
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
    #[doc = "Bits 0:31 - bit i to enable modem_diag\\[i\\] into gpio matrix. 1:enable modem_diag\\[i\\] into gpio matrix. 0:enable other signals into gpio matrix"]
    #[inline(always)]
    pub fn modem_diag_en(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - bit i to enable modem_diag\\[i\\] into gpio matrix. 1:enable modem_diag\\[i\\] into gpio matrix. 0:enable other signals into gpio matrix"]
    #[inline(always)]
    pub fn modem_diag_en(&mut self) -> crate::FieldWriter<'_, MODEM_DIAG_EN_SPEC, 32, u32> {
        <crate::FieldWriter<'_, MODEM_DIAG_EN_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`MODEM_DIAG_EN` register"]
pub struct MODEM_DIAG_EN_SPEC;
unsafe impl crate::RegisterSpec for MODEM_DIAG_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
