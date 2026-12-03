#[doc = "Register `DLY_NUM_DUMP_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DLY_NUM_DUMP_CONF` writer"]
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
    #[doc = "Bit 0 - needs field desc"]
    #[inline(always)]
    pub fn dump_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:7 - needs field desc"]
    #[inline(always)]
    pub fn dump_cell_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 0x7f) as u8)
    }
    #[doc = "Bits 8:23 - needs field desc"]
    #[inline(always)]
    pub fn dump_eof_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 8) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - needs field desc"]
    #[inline(always)]
    pub fn dump_en(&mut self) -> crate::BitWriter<'_, DLY_NUM_DUMP_CONF_SPEC> {
        <crate::BitWriter<'_, DLY_NUM_DUMP_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:7 - needs field desc"]
    #[inline(always)]
    pub fn dump_cell_sel(&mut self) -> crate::FieldWriter<'_, DLY_NUM_DUMP_CONF_SPEC, 7> {
        <crate::FieldWriter<'_, DLY_NUM_DUMP_CONF_SPEC, 7>>::new(self, 1)
    }
    #[doc = "Bits 8:23 - needs field desc"]
    #[inline(always)]
    pub fn dump_eof_num(&mut self) -> crate::FieldWriter<'_, DLY_NUM_DUMP_CONF_SPEC, 16, u16> {
        <crate::FieldWriter<'_, DLY_NUM_DUMP_CONF_SPEC, 16, u16>>::new(self, 8)
    }
}
#[doc = "`DLY_NUM_DUMP_CONF` register"]
pub struct DLY_NUM_DUMP_CONF_SPEC;
unsafe impl crate::RegisterSpec for DLY_NUM_DUMP_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x00ff_ff00;
}
