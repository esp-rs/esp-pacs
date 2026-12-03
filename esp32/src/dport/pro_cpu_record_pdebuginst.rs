#[doc = "Register `PRO_CPU_RECORD_PDEBUGINST` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PRO_CPU_RECORD_PDEBUGINST` writer"]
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
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn record_pro_pdebuginst(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn record_pdebuginst_sz(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 12:14"]
    #[inline(always)]
    pub fn record_pdebuginst_isrc(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn record_pdebuginst_loop_rep(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn record_pdebuginst_loop(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bits 24:27"]
    #[inline(always)]
    pub fn record_pdebuginst_cintl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn record_pdebuginst_sz(
        &mut self,
    ) -> crate::FieldWriter<'_, PRO_CPU_RECORD_PDEBUGINST_SPEC, 8> {
        <crate::FieldWriter<'_, PRO_CPU_RECORD_PDEBUGINST_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 12:14"]
    #[inline(always)]
    pub fn record_pdebuginst_isrc(
        &mut self,
    ) -> crate::FieldWriter<'_, PRO_CPU_RECORD_PDEBUGINST_SPEC, 3> {
        <crate::FieldWriter<'_, PRO_CPU_RECORD_PDEBUGINST_SPEC, 3>>::new(self, 12)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn record_pdebuginst_loop_rep(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGINST_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGINST_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn record_pdebuginst_loop(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGINST_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGINST_SPEC>>::new(self, 21)
    }
    #[doc = "Bits 24:27"]
    #[inline(always)]
    pub fn record_pdebuginst_cintl(
        &mut self,
    ) -> crate::FieldWriter<'_, PRO_CPU_RECORD_PDEBUGINST_SPEC, 4> {
        <crate::FieldWriter<'_, PRO_CPU_RECORD_PDEBUGINST_SPEC, 4>>::new(self, 24)
    }
}
#[doc = "`PRO_CPU_RECORD_PDEBUGINST` register"]
pub struct PRO_CPU_RECORD_PDEBUGINST_SPEC;
unsafe impl crate::RegisterSpec for PRO_CPU_RECORD_PDEBUGINST_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
