#[doc = "Register `STATUS3` reader"]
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
    #[doc = "Bits 0:8 - component y transferred from rgb input"]
    #[inline(always)]
    pub fn yo(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bit 9 - component y valid signal, high active"]
    #[inline(always)]
    pub fn y_ready(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bits 10:18 - component cb transferred from rgb input"]
    #[inline(always)]
    pub fn cbo(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 10) & 0x01ff) as u16)
    }
    #[doc = "Bit 19 - component cb valid signal, high active"]
    #[inline(always)]
    pub fn cb_ready(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bits 20:28 - component cr transferred from rgb input"]
    #[inline(always)]
    pub fn cro(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 20) & 0x01ff) as u16)
    }
    #[doc = "Bit 29 - component cr valid signal, high active"]
    #[inline(always)]
    pub fn cr_ready(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
}
#[doc = "`STATUS3` register"]
pub struct STATUS3_SPEC;
unsafe impl crate::RegisterSpec for STATUS3_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
