#[doc = "Register `CLK_CONF_POWER_ST` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLK_CONF_POWER_ST` writer"]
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
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn clk_zb_st_map(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15"]
    #[inline(always)]
    pub fn clk_fe_st_map(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn clk_bt_st_map(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:23"]
    #[inline(always)]
    pub fn clk_wifi_st_map(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bits 24:27"]
    #[inline(always)]
    pub fn clk_modem_peri_st_map(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bits 28:31"]
    #[inline(always)]
    pub fn clk_modem_apb_st_map(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn clk_zb_st_map(&mut self) -> crate::FieldWriter<'_, CLK_CONF_POWER_ST_SPEC, 4> {
        <crate::FieldWriter<'_, CLK_CONF_POWER_ST_SPEC, 4>>::new(self, 8)
    }
    #[doc = "Bits 12:15"]
    #[inline(always)]
    pub fn clk_fe_st_map(&mut self) -> crate::FieldWriter<'_, CLK_CONF_POWER_ST_SPEC, 4> {
        <crate::FieldWriter<'_, CLK_CONF_POWER_ST_SPEC, 4>>::new(self, 12)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn clk_bt_st_map(&mut self) -> crate::FieldWriter<'_, CLK_CONF_POWER_ST_SPEC, 4> {
        <crate::FieldWriter<'_, CLK_CONF_POWER_ST_SPEC, 4>>::new(self, 16)
    }
    #[doc = "Bits 20:23"]
    #[inline(always)]
    pub fn clk_wifi_st_map(&mut self) -> crate::FieldWriter<'_, CLK_CONF_POWER_ST_SPEC, 4> {
        <crate::FieldWriter<'_, CLK_CONF_POWER_ST_SPEC, 4>>::new(self, 20)
    }
    #[doc = "Bits 24:27"]
    #[inline(always)]
    pub fn clk_modem_peri_st_map(&mut self) -> crate::FieldWriter<'_, CLK_CONF_POWER_ST_SPEC, 4> {
        <crate::FieldWriter<'_, CLK_CONF_POWER_ST_SPEC, 4>>::new(self, 24)
    }
    #[doc = "Bits 28:31"]
    #[inline(always)]
    pub fn clk_modem_apb_st_map(&mut self) -> crate::FieldWriter<'_, CLK_CONF_POWER_ST_SPEC, 4> {
        <crate::FieldWriter<'_, CLK_CONF_POWER_ST_SPEC, 4>>::new(self, 28)
    }
}
#[doc = "`CLK_CONF_POWER_ST` register"]
pub struct CLK_CONF_POWER_ST_SPEC;
unsafe impl crate::RegisterSpec for CLK_CONF_POWER_ST_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
