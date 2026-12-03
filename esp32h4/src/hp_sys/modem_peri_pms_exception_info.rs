#[doc = "Register `MODEM_PERI_PMS_EXCEPTION_INFO` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Represents whether the modem peripheral pms has been triggered.\\\\ 0: No triggered\\\\ 1: Has been triggered\\\\"]
    #[inline(always)]
    pub fn modem_peri_pms_exception_det(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:5 - Represents the master id when modem peripheral pms has been triggered.\\\\"]
    #[inline(always)]
    pub fn modem_peri_pms_exception_id(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 0x1f) as u8)
    }
    #[doc = "Bits 6:7 - Represents the security mode when modem peripheral pms has been triggered.\\\\"]
    #[inline(always)]
    pub fn modem_peri_pms_exception_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:31 - Represents the access address (bit23~bit0) when modem peripheral pms has been triggered.\\\\"]
    #[inline(always)]
    pub fn modem_peri_pms_exception_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 8) & 0x00ff_ffff)
    }
}
#[doc = "`MODEM_PERI_PMS_EXCEPTION_INFO` register"]
pub struct MODEM_PERI_PMS_EXCEPTION_INFO_SPEC;
unsafe impl crate::RegisterSpec for MODEM_PERI_PMS_EXCEPTION_INFO_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
