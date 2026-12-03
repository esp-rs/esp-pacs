#[doc = "Register `CTL1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CTL1` writer"]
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
    #[doc = "Bits 0:2 - NA"]
    #[inline(always)]
    pub fn ch1_ar_prot(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5 - NA"]
    #[inline(always)]
    pub fn ch1_aw_prot(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bit 6 - NA"]
    #[inline(always)]
    pub fn ch1_arlen_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 7:14 - NA"]
    #[inline(always)]
    pub fn ch1_arlen(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0xff) as u8)
    }
    #[doc = "Bit 15 - NA"]
    #[inline(always)]
    pub fn ch1_awlen_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:23 - NA"]
    #[inline(always)]
    pub fn ch1_awlen(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bit 24 - NA"]
    #[inline(always)]
    pub fn ch1_src_stat_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - NA"]
    #[inline(always)]
    pub fn ch1_dst_stat_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - NA"]
    #[inline(always)]
    pub fn ch1_ioc_blktfr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 30 - NA"]
    #[inline(always)]
    pub fn ch1_shadowreg_or_lli_last(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - NA"]
    #[inline(always)]
    pub fn ch1_shadowreg_or_lli_valid(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:2 - NA"]
    #[inline(always)]
    pub fn ch1_ar_prot(&mut self) -> crate::FieldWriter<'_, CTL1_SPEC, 3> {
        <crate::FieldWriter<'_, CTL1_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 3:5 - NA"]
    #[inline(always)]
    pub fn ch1_aw_prot(&mut self) -> crate::FieldWriter<'_, CTL1_SPEC, 3> {
        <crate::FieldWriter<'_, CTL1_SPEC, 3>>::new(self, 3)
    }
    #[doc = "Bit 6 - NA"]
    #[inline(always)]
    pub fn ch1_arlen_en(&mut self) -> crate::BitWriter<'_, CTL1_SPEC> {
        <crate::BitWriter<'_, CTL1_SPEC>>::new(self, 6)
    }
    #[doc = "Bits 7:14 - NA"]
    #[inline(always)]
    pub fn ch1_arlen(&mut self) -> crate::FieldWriter<'_, CTL1_SPEC, 8> {
        <crate::FieldWriter<'_, CTL1_SPEC, 8>>::new(self, 7)
    }
    #[doc = "Bit 15 - NA"]
    #[inline(always)]
    pub fn ch1_awlen_en(&mut self) -> crate::BitWriter<'_, CTL1_SPEC> {
        <crate::BitWriter<'_, CTL1_SPEC>>::new(self, 15)
    }
    #[doc = "Bits 16:23 - NA"]
    #[inline(always)]
    pub fn ch1_awlen(&mut self) -> crate::FieldWriter<'_, CTL1_SPEC, 8> {
        <crate::FieldWriter<'_, CTL1_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bit 24 - NA"]
    #[inline(always)]
    pub fn ch1_src_stat_en(&mut self) -> crate::BitWriter<'_, CTL1_SPEC> {
        <crate::BitWriter<'_, CTL1_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - NA"]
    #[inline(always)]
    pub fn ch1_dst_stat_en(&mut self) -> crate::BitWriter<'_, CTL1_SPEC> {
        <crate::BitWriter<'_, CTL1_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - NA"]
    #[inline(always)]
    pub fn ch1_ioc_blktfr(&mut self) -> crate::BitWriter<'_, CTL1_SPEC> {
        <crate::BitWriter<'_, CTL1_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 30 - NA"]
    #[inline(always)]
    pub fn ch1_shadowreg_or_lli_last(&mut self) -> crate::BitWriter<'_, CTL1_SPEC> {
        <crate::BitWriter<'_, CTL1_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - NA"]
    #[inline(always)]
    pub fn ch1_shadowreg_or_lli_valid(&mut self) -> crate::BitWriter<'_, CTL1_SPEC> {
        <crate::BitWriter<'_, CTL1_SPEC>>::new(self, 31)
    }
}
#[doc = "`CTL1` register"]
pub struct CTL1_SPEC;
unsafe impl crate::RegisterSpec for CTL1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
