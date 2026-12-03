#[doc = "Register `HP_POR_RST_BYPASS_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HP_POR_RST_BYPASS_CTRL` writer"]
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
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn hp_po_cpu_rstn_bypass_ctrl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn hp_po_cnnt_rstn_bypass_ctrl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn hp_po_alive_rstn_bypass_ctrl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31"]
    #[inline(always)]
    pub fn hp_po_rstn_bypass_ctrl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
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
    pub fn hp_po_cpu_rstn_bypass_ctrl(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_POR_RST_BYPASS_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, HP_POR_RST_BYPASS_CTRL_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn hp_po_cnnt_rstn_bypass_ctrl(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_POR_RST_BYPASS_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, HP_POR_RST_BYPASS_CTRL_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn hp_po_alive_rstn_bypass_ctrl(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_POR_RST_BYPASS_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, HP_POR_RST_BYPASS_CTRL_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:31"]
    #[inline(always)]
    pub fn hp_po_rstn_bypass_ctrl(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_POR_RST_BYPASS_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, HP_POR_RST_BYPASS_CTRL_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`HP_POR_RST_BYPASS_CTRL` register"]
pub struct HP_POR_RST_BYPASS_CTRL_SPEC;
unsafe impl crate::RegisterSpec for HP_POR_RST_BYPASS_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xffff_ffff;
}
