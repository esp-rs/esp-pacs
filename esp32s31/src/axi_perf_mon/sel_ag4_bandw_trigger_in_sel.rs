#[doc = "Register `SEL_AG4_BANDW_TRIGGER_IN_SEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SEL_AG4_BANDW_TRIGGER_IN_SEL` writer"]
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
    #[doc = "Bits 0:3 - Read average bandwidth test, trigger enable by soc, sel source, SW register config is one source"]
    #[inline(always)]
    pub fn sel_ag4_rd_bandw_trigger_en_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Read average bandwidth test, trigger by soc, sel source, SW register config is one source"]
    #[inline(always)]
    pub fn sel_ag4_rd_bandw_trigger_stop_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - Write average bandwidth test, trigger enable by soc, sel source, SW register config is one source"]
    #[inline(always)]
    pub fn sel_ag4_wr_bandw_trigger_en_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15 - Write average bandwidth test, trigger enable by soc, sel source, SW register config is one source"]
    #[inline(always)]
    pub fn sel_ag4_wr_bandw_trigger_stop_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - Read average bandwidth test, trigger enable by soc, sel source, SW register config is one source"]
    #[inline(always)]
    pub fn sel_ag4_rd_bandw_trigger_en_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, SEL_AG4_BANDW_TRIGGER_IN_SEL_SPEC, 4> {
        <crate::FieldWriter<'_, SEL_AG4_BANDW_TRIGGER_IN_SEL_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7 - Read average bandwidth test, trigger by soc, sel source, SW register config is one source"]
    #[inline(always)]
    pub fn sel_ag4_rd_bandw_trigger_stop_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, SEL_AG4_BANDW_TRIGGER_IN_SEL_SPEC, 4> {
        <crate::FieldWriter<'_, SEL_AG4_BANDW_TRIGGER_IN_SEL_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bits 8:11 - Write average bandwidth test, trigger enable by soc, sel source, SW register config is one source"]
    #[inline(always)]
    pub fn sel_ag4_wr_bandw_trigger_en_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, SEL_AG4_BANDW_TRIGGER_IN_SEL_SPEC, 4> {
        <crate::FieldWriter<'_, SEL_AG4_BANDW_TRIGGER_IN_SEL_SPEC, 4>>::new(self, 8)
    }
    #[doc = "Bits 12:15 - Write average bandwidth test, trigger enable by soc, sel source, SW register config is one source"]
    #[inline(always)]
    pub fn sel_ag4_wr_bandw_trigger_stop_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, SEL_AG4_BANDW_TRIGGER_IN_SEL_SPEC, 4> {
        <crate::FieldWriter<'_, SEL_AG4_BANDW_TRIGGER_IN_SEL_SPEC, 4>>::new(self, 12)
    }
}
#[doc = "`SEL_AG4_BANDW_TRIGGER_IN_SEL` register"]
pub struct SEL_AG4_BANDW_TRIGGER_IN_SEL_SPEC;
unsafe impl crate::RegisterSpec for SEL_AG4_BANDW_TRIGGER_IN_SEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
