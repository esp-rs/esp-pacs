#[doc = "Register `CMD` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CMD` writer"]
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
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn axi_cmd(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn rd_wr_chan(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn axi_master_port(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn axi_err_bit(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn axi_soft_reset_bit(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn axi_rd_wr_cmd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn axi_cmd_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn axi_cmd(&mut self) -> crate::FieldWriter<'_, CMD_SPEC, 3> {
        <crate::FieldWriter<'_, CMD_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn rd_wr_chan(&mut self) -> crate::BitWriter<'_, CMD_SPEC> {
        <crate::BitWriter<'_, CMD_SPEC>>::new(self, 7)
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn axi_master_port(&mut self) -> crate::FieldWriter<'_, CMD_SPEC, 4> {
        <crate::FieldWriter<'_, CMD_SPEC, 4>>::new(self, 8)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn axi_soft_reset_bit(&mut self) -> crate::BitWriter<'_, CMD_SPEC> {
        <crate::BitWriter<'_, CMD_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn axi_rd_wr_cmd(&mut self) -> crate::BitWriter<'_, CMD_SPEC> {
        <crate::BitWriter<'_, CMD_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn axi_cmd_en(&mut self) -> crate::BitWriter<'_, CMD_SPEC> {
        <crate::BitWriter<'_, CMD_SPEC>>::new(self, 31)
    }
}
#[doc = "`CMD` register"]
pub struct CMD_SPEC;
unsafe impl crate::RegisterSpec for CMD_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
