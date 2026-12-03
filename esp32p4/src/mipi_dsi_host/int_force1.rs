#[doc = "Register `INT_FORCE1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INT_FORCE1` writer"]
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
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn force_to_hs_tx(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn force_to_lp_rx(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn force_ecc_single_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn force_ecc_milti_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - NA"]
    #[inline(always)]
    pub fn force_crc_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - NA"]
    #[inline(always)]
    pub fn force_pkt_size_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - NA"]
    #[inline(always)]
    pub fn force_eopt_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - NA"]
    #[inline(always)]
    pub fn force_dpi_pld_wr_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - NA"]
    #[inline(always)]
    pub fn force_gen_cmd_wr_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - NA"]
    #[inline(always)]
    pub fn force_gen_pld_wr_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - NA"]
    #[inline(always)]
    pub fn force_gen_pld_send_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - NA"]
    #[inline(always)]
    pub fn force_gen_pld_rd_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - NA"]
    #[inline(always)]
    pub fn force_gen_pld_recev_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 19 - NA"]
    #[inline(always)]
    pub fn force_dpi_buff_pld_under(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn force_to_hs_tx(&mut self) -> crate::BitWriter<'_, INT_FORCE1_SPEC> {
        <crate::BitWriter<'_, INT_FORCE1_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn force_to_lp_rx(&mut self) -> crate::BitWriter<'_, INT_FORCE1_SPEC> {
        <crate::BitWriter<'_, INT_FORCE1_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn force_ecc_single_err(&mut self) -> crate::BitWriter<'_, INT_FORCE1_SPEC> {
        <crate::BitWriter<'_, INT_FORCE1_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn force_ecc_milti_err(&mut self) -> crate::BitWriter<'_, INT_FORCE1_SPEC> {
        <crate::BitWriter<'_, INT_FORCE1_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - NA"]
    #[inline(always)]
    pub fn force_crc_err(&mut self) -> crate::BitWriter<'_, INT_FORCE1_SPEC> {
        <crate::BitWriter<'_, INT_FORCE1_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - NA"]
    #[inline(always)]
    pub fn force_pkt_size_err(&mut self) -> crate::BitWriter<'_, INT_FORCE1_SPEC> {
        <crate::BitWriter<'_, INT_FORCE1_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - NA"]
    #[inline(always)]
    pub fn force_eopt_err(&mut self) -> crate::BitWriter<'_, INT_FORCE1_SPEC> {
        <crate::BitWriter<'_, INT_FORCE1_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - NA"]
    #[inline(always)]
    pub fn force_dpi_pld_wr_err(&mut self) -> crate::BitWriter<'_, INT_FORCE1_SPEC> {
        <crate::BitWriter<'_, INT_FORCE1_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - NA"]
    #[inline(always)]
    pub fn force_gen_cmd_wr_err(&mut self) -> crate::BitWriter<'_, INT_FORCE1_SPEC> {
        <crate::BitWriter<'_, INT_FORCE1_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - NA"]
    #[inline(always)]
    pub fn force_gen_pld_wr_err(&mut self) -> crate::BitWriter<'_, INT_FORCE1_SPEC> {
        <crate::BitWriter<'_, INT_FORCE1_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - NA"]
    #[inline(always)]
    pub fn force_gen_pld_send_err(&mut self) -> crate::BitWriter<'_, INT_FORCE1_SPEC> {
        <crate::BitWriter<'_, INT_FORCE1_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - NA"]
    #[inline(always)]
    pub fn force_gen_pld_rd_err(&mut self) -> crate::BitWriter<'_, INT_FORCE1_SPEC> {
        <crate::BitWriter<'_, INT_FORCE1_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - NA"]
    #[inline(always)]
    pub fn force_gen_pld_recev_err(&mut self) -> crate::BitWriter<'_, INT_FORCE1_SPEC> {
        <crate::BitWriter<'_, INT_FORCE1_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 19 - NA"]
    #[inline(always)]
    pub fn force_dpi_buff_pld_under(&mut self) -> crate::BitWriter<'_, INT_FORCE1_SPEC> {
        <crate::BitWriter<'_, INT_FORCE1_SPEC>>::new(self, 19)
    }
}
#[doc = "`INT_FORCE1` register"]
pub struct INT_FORCE1_SPEC;
unsafe impl crate::RegisterSpec for INT_FORCE1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
