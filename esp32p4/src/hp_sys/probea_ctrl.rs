#[doc = "Register `PROBEA_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PROBEA_CTRL` writer"]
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
    #[doc = "Bits 0:15 - Tihs field is used to selec probe_group from probe_group0 to probe_group15 for module's probe_out\\[31:0\\] in a mode"]
    #[inline(always)]
    pub fn reg_probe_a_mod_sel(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:23 - Tihs field is used to selec module's probe_out\\[31:0\\] as probe out in a mode"]
    #[inline(always)]
    pub fn reg_probe_a_top_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:25 - Tihs field is used to selec probe_out\\[31:16\\]"]
    #[inline(always)]
    pub fn reg_probe_l_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bits 26:27 - Tihs field is used to selec probe_out\\[31:16\\]"]
    #[inline(always)]
    pub fn reg_probe_h_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bit 28 - Set this bit to enable global debug probe in hp system."]
    #[inline(always)]
    pub fn reg_probe_global_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - Tihs field is used to selec probe_group from probe_group0 to probe_group15 for module's probe_out\\[31:0\\] in a mode"]
    #[inline(always)]
    pub fn reg_probe_a_mod_sel(&mut self) -> crate::FieldWriter<'_, PROBEA_CTRL_SPEC, 16, u16> {
        <crate::FieldWriter<'_, PROBEA_CTRL_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:23 - Tihs field is used to selec module's probe_out\\[31:0\\] as probe out in a mode"]
    #[inline(always)]
    pub fn reg_probe_a_top_sel(&mut self) -> crate::FieldWriter<'_, PROBEA_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, PROBEA_CTRL_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:25 - Tihs field is used to selec probe_out\\[31:16\\]"]
    #[inline(always)]
    pub fn reg_probe_l_sel(&mut self) -> crate::FieldWriter<'_, PROBEA_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, PROBEA_CTRL_SPEC, 2>>::new(self, 24)
    }
    #[doc = "Bits 26:27 - Tihs field is used to selec probe_out\\[31:16\\]"]
    #[inline(always)]
    pub fn reg_probe_h_sel(&mut self) -> crate::FieldWriter<'_, PROBEA_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, PROBEA_CTRL_SPEC, 2>>::new(self, 26)
    }
    #[doc = "Bit 28 - Set this bit to enable global debug probe in hp system."]
    #[inline(always)]
    pub fn reg_probe_global_en(&mut self) -> crate::BitWriter<'_, PROBEA_CTRL_SPEC> {
        <crate::BitWriter<'_, PROBEA_CTRL_SPEC>>::new(self, 28)
    }
}
#[doc = "`PROBEA_CTRL` register"]
pub struct PROBEA_CTRL_SPEC;
unsafe impl crate::RegisterSpec for PROBEA_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
