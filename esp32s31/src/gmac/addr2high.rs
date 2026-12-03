#[doc = "Register `ADDR2HIGH` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ADDR2HIGH` writer"]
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
    #[doc = "Bits 0:15 - This register is present only when Enable MAC Address2 is selected in coreConsultant _See Table 78_"]
    #[inline(always)]
    pub fn addrhi_2(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 24:29 - This register is present only when Enable MAC Address2 is selected in coreConsultant _See Table 78_"]
    #[inline(always)]
    pub fn mbc_2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x3f) as u8)
    }
    #[doc = "Bit 30 - This register is present only when Enable MAC Address2 is selected in coreConsultant _See Table 78_"]
    #[inline(always)]
    pub fn sa_2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - This register is present only when Enable MAC Address2 is selected in coreConsultant _See Table 78_"]
    #[inline(always)]
    pub fn ae_2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - This register is present only when Enable MAC Address2 is selected in coreConsultant _See Table 78_"]
    #[inline(always)]
    pub fn addrhi_2(&mut self) -> crate::FieldWriter<'_, ADDR2HIGH_SPEC, 16, u16> {
        <crate::FieldWriter<'_, ADDR2HIGH_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 24:29 - This register is present only when Enable MAC Address2 is selected in coreConsultant _See Table 78_"]
    #[inline(always)]
    pub fn mbc_2(&mut self) -> crate::FieldWriter<'_, ADDR2HIGH_SPEC, 6> {
        <crate::FieldWriter<'_, ADDR2HIGH_SPEC, 6>>::new(self, 24)
    }
    #[doc = "Bit 30 - This register is present only when Enable MAC Address2 is selected in coreConsultant _See Table 78_"]
    #[inline(always)]
    pub fn sa_2(&mut self) -> crate::BitWriter<'_, ADDR2HIGH_SPEC> {
        <crate::BitWriter<'_, ADDR2HIGH_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - This register is present only when Enable MAC Address2 is selected in coreConsultant _See Table 78_"]
    #[inline(always)]
    pub fn ae_2(&mut self) -> crate::BitWriter<'_, ADDR2HIGH_SPEC> {
        <crate::BitWriter<'_, ADDR2HIGH_SPEC>>::new(self, 31)
    }
}
#[doc = "`ADDR2HIGH` register"]
pub struct ADDR2HIGH_SPEC;
unsafe impl crate::RegisterSpec for ADDR2HIGH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xffff;
}
