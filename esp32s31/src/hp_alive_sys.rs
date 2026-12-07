#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00 - HP Clock Control Register."]
    #[inline(always)]
    pub const fn hp_clk_ctrl(self) -> HP_CLK_CTRL {
        unsafe { <HP_CLK_CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - HP Clock Control Register."]
    #[inline(always)]
    pub const fn hp_pad_parlio_ctrl(self) -> HP_PAD_PARLIO_CTRL {
        unsafe { <HP_PAD_PARLIO_CTRL>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - HP Clock Control Register."]
    #[inline(always)]
    pub const fn hp_pad_i2s0_ctrl(self) -> HP_PAD_I2S0_CTRL {
        unsafe { <HP_PAD_I2S0_CTRL>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - HP Clock Control Register."]
    #[inline(always)]
    pub const fn hp_pad_i2s1_ctrl(self) -> HP_PAD_I2S1_CTRL {
        unsafe { <HP_PAD_I2S1_CTRL>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - HP Clock Control Register."]
    #[inline(always)]
    pub const fn hp_pad_uart0_ctrl(self) -> HP_PAD_UART0_CTRL {
        unsafe { <HP_PAD_UART0_CTRL>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - HP Clock Control Register."]
    #[inline(always)]
    pub const fn hp_pad_uart1_ctrl(self) -> HP_PAD_UART1_CTRL {
        unsafe { <HP_PAD_UART1_CTRL>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - HP Clock Control Register."]
    #[inline(always)]
    pub const fn hp_pad_uart2_ctrl(self) -> HP_PAD_UART2_CTRL {
        unsafe { <HP_PAD_UART2_CTRL>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - HP Clock Control Register."]
    #[inline(always)]
    pub const fn hp_pad_uart3_ctrl(self) -> HP_PAD_UART3_CTRL {
        unsafe { <HP_PAD_UART3_CTRL>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - need_des"]
    #[inline(always)]
    pub const fn modem_clk_aon(self) -> MODEM_CLK_AON {
        unsafe { <MODEM_CLK_AON>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - need_des"]
    #[inline(always)]
    pub const fn usb_ctrl(self) -> USB_CTRL {
        unsafe { <USB_CTRL>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - configure rmemory power in lp system register"]
    #[inline(always)]
    pub const fn hp_tcm_mem_lp_ctrl(self) -> HP_TCM_MEM_LP_CTRL {
        unsafe { <HP_TCM_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - configure rmemory power in lp system register"]
    #[inline(always)]
    pub const fn flash_mmu_mem_lp_ctrl(self) -> FLASH_MMU_MEM_LP_CTRL {
        unsafe { <FLASH_MMU_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - configure rmemory power in lp system register"]
    #[inline(always)]
    pub const fn psram_mmu_mem_lp_ctrl(self) -> PSRAM_MMU_MEM_LP_CTRL {
        unsafe { <PSRAM_MMU_MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - spram mem aux ctrl , control TOP/CNNT/MODEM power domain"]
    #[inline(always)]
    pub const fn spram_mem_aux_ctrl(self) -> SPRAM_MEM_AUX_CTRL {
        unsafe { <SPRAM_MEM_AUX_CTRL>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - sprf mem aux ctrl , control TOP/CNNT power domain"]
    #[inline(always)]
    pub const fn sprf_mem_aux_ctrl(self) -> SPRF_MEM_AUX_CTRL {
        unsafe { <SPRF_MEM_AUX_CTRL>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x40 - need_des"]
    #[inline(always)]
    pub const fn sdprf_mem_aux_ctrl(self) -> SDPRF_MEM_AUX_CTRL {
        unsafe { <SDPRF_MEM_AUX_CTRL>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - need_des"]
    #[inline(always)]
    pub const fn cpu_sprom_mem_aux_ctrl(self) -> CPU_SPROM_MEM_AUX_CTRL {
        unsafe { <CPU_SPROM_MEM_AUX_CTRL>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - need_des"]
    #[inline(always)]
    pub const fn cpu_sprf_mem_aux_ctrl(self) -> CPU_SPRF_MEM_AUX_CTRL {
        unsafe { <CPU_SPRF_MEM_AUX_CTRL>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x7c - intr hp2lp configuration register 0"]
    #[inline(always)]
    pub const fn intr_hp2lp_conf_0(self) -> INTR_HP2LP_CONF_0 {
        unsafe { <INTR_HP2LP_CONF_0>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - intr hp2lp configuration register 1"]
    #[inline(always)]
    pub const fn intr_hp2lp_conf_1(self) -> INTR_HP2LP_CONF_1 {
        unsafe { <INTR_HP2LP_CONF_1>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - intr hp2lp configuration register 2"]
    #[inline(always)]
    pub const fn intr_hp2lp_conf_2(self) -> INTR_HP2LP_CONF_2 {
        unsafe { <INTR_HP2LP_CONF_2>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - intr hp2lp configuration register 3"]
    #[inline(always)]
    pub const fn intr_hp2lp_conf_3(self) -> INTR_HP2LP_CONF_3 {
        unsafe { <INTR_HP2LP_CONF_3>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - intr hp2lp configuration register 4"]
    #[inline(always)]
    pub const fn intr_hp2lp_conf_4(self) -> INTR_HP2LP_CONF_4 {
        unsafe { <INTR_HP2LP_CONF_4>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - intr hp2lp status register 0"]
    #[inline(always)]
    pub const fn intr_hp2lp_status_0(self) -> INTR_HP2LP_STATUS_0 {
        unsafe { <INTR_HP2LP_STATUS_0>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - intr hp2lp status register 1"]
    #[inline(always)]
    pub const fn intr_hp2lp_status_1(self) -> INTR_HP2LP_STATUS_1 {
        unsafe { <INTR_HP2LP_STATUS_1>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - intr hp2lp status register 2"]
    #[inline(always)]
    pub const fn intr_hp2lp_status_2(self) -> INTR_HP2LP_STATUS_2 {
        unsafe { <INTR_HP2LP_STATUS_2>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - intr hp2lp status register 3"]
    #[inline(always)]
    pub const fn intr_hp2lp_status_3(self) -> INTR_HP2LP_STATUS_3 {
        unsafe { <INTR_HP2LP_STATUS_3>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - intr hp2lp status register 4"]
    #[inline(always)]
    pub const fn intr_hp2lp_status_4(self) -> INTR_HP2LP_STATUS_4 {
        unsafe { <INTR_HP2LP_STATUS_4>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - spram mem aux ctrl , control CPU power domain"]
    #[inline(always)]
    pub const fn cpu_spram_mem_aux_ctrl(self) -> CPU_SPRAM_MEM_AUX_CTRL {
        unsafe { <CPU_SPRAM_MEM_AUX_CTRL>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - bus clock gating bypass configuration register"]
    #[inline(always)]
    pub const fn bus_clock_gate_bypass(self) -> BUS_CLOCK_GATE_BYPASS {
        unsafe { <BUS_CLOCK_GATE_BYPASS>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - bus clock gating bypass configuration register"]
    #[inline(always)]
    pub const fn rst_event_bypass(self) -> RST_EVENT_BYPASS {
        unsafe { <RST_EVENT_BYPASS>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - usb_otghs Control configuration register"]
    #[inline(always)]
    pub const fn usb_otghs_ctrl(self) -> USB_OTGHS_CTRL {
        unsafe { <USB_OTGHS_CTRL>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0x3fc - need_des"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "HP Clock Control Register.\n\nRead-write, reset value `0xfffe_0000`. Fields: [`R`](hp_clk_ctrl::R), [`W`](hp_clk_ctrl::W)."]
pub type HP_CLK_CTRL = crate::Reg<hp_clk_ctrl::HP_CLK_CTRL_SPEC>;
#[doc = "HP Clock Control Register."]
pub mod hp_clk_ctrl;
#[doc = "HP Clock Control Register.\n\nRead-write, reset value `0xc000_0000`. Fields: [`R`](hp_pad_parlio_ctrl::R), [`W`](hp_pad_parlio_ctrl::W)."]
pub type HP_PAD_PARLIO_CTRL = crate::Reg<hp_pad_parlio_ctrl::HP_PAD_PARLIO_CTRL_SPEC>;
#[doc = "HP Clock Control Register."]
pub mod hp_pad_parlio_ctrl;
#[doc = "HP Clock Control Register.\n\nRead-write, reset value `0x8000_0000`. Fields: [`R`](hp_pad_i2s0_ctrl::R), [`W`](hp_pad_i2s0_ctrl::W)."]
pub type HP_PAD_I2S0_CTRL = crate::Reg<hp_pad_i2s0_ctrl::HP_PAD_I2S0_CTRL_SPEC>;
#[doc = "HP Clock Control Register."]
pub mod hp_pad_i2s0_ctrl;
#[doc = "HP Clock Control Register.\n\nRead-write, reset value `0x8000_0000`. Fields: [`R`](hp_pad_i2s1_ctrl::R), [`W`](hp_pad_i2s1_ctrl::W)."]
pub type HP_PAD_I2S1_CTRL = crate::Reg<hp_pad_i2s1_ctrl::HP_PAD_I2S1_CTRL_SPEC>;
#[doc = "HP Clock Control Register."]
pub mod hp_pad_i2s1_ctrl;
#[doc = "HP Clock Control Register.\n\nRead-write, reset value `0x8000_0000`. Fields: [`R`](hp_pad_uart0_ctrl::R), [`W`](hp_pad_uart0_ctrl::W)."]
pub type HP_PAD_UART0_CTRL = crate::Reg<hp_pad_uart0_ctrl::HP_PAD_UART0_CTRL_SPEC>;
#[doc = "HP Clock Control Register."]
pub mod hp_pad_uart0_ctrl;
#[doc = "HP Clock Control Register.\n\nRead-write, reset value `0x8000_0000`. Fields: [`R`](hp_pad_uart1_ctrl::R), [`W`](hp_pad_uart1_ctrl::W)."]
pub type HP_PAD_UART1_CTRL = crate::Reg<hp_pad_uart1_ctrl::HP_PAD_UART1_CTRL_SPEC>;
#[doc = "HP Clock Control Register."]
pub mod hp_pad_uart1_ctrl;
#[doc = "HP Clock Control Register.\n\nRead-write, reset value `0x8000_0000`. Fields: [`R`](hp_pad_uart2_ctrl::R), [`W`](hp_pad_uart2_ctrl::W)."]
pub type HP_PAD_UART2_CTRL = crate::Reg<hp_pad_uart2_ctrl::HP_PAD_UART2_CTRL_SPEC>;
#[doc = "HP Clock Control Register."]
pub mod hp_pad_uart2_ctrl;
#[doc = "HP Clock Control Register.\n\nRead-write, reset value `0x8000_0000`. Fields: [`R`](hp_pad_uart3_ctrl::R), [`W`](hp_pad_uart3_ctrl::W)."]
pub type HP_PAD_UART3_CTRL = crate::Reg<hp_pad_uart3_ctrl::HP_PAD_UART3_CTRL_SPEC>;
#[doc = "HP Clock Control Register."]
pub mod hp_pad_uart3_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x8000_0000`. Fields: [`R`](modem_clk_aon::R), [`W`](modem_clk_aon::W)."]
pub type MODEM_CLK_AON = crate::Reg<modem_clk_aon::MODEM_CLK_AON_SPEC>;
#[doc = "need_des"]
pub mod modem_clk_aon;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](usb_ctrl::R), [`W`](usb_ctrl::W)."]
pub type USB_CTRL = crate::Reg<usb_ctrl::USB_CTRL_SPEC>;
#[doc = "need_des"]
pub mod usb_ctrl;
#[doc = "configure rmemory power in lp system register\n\nRead-write, reset value `0`. Fields: [`R`](hp_tcm_mem_lp_ctrl::R), [`W`](hp_tcm_mem_lp_ctrl::W)."]
pub type HP_TCM_MEM_LP_CTRL = crate::Reg<hp_tcm_mem_lp_ctrl::HP_TCM_MEM_LP_CTRL_SPEC>;
#[doc = "configure rmemory power in lp system register"]
pub mod hp_tcm_mem_lp_ctrl;
#[doc = "configure rmemory power in lp system register\n\nRead-write, reset value `0`. Fields: [`R`](flash_mmu_mem_lp_ctrl::R), [`W`](flash_mmu_mem_lp_ctrl::W)."]
pub type FLASH_MMU_MEM_LP_CTRL = crate::Reg<flash_mmu_mem_lp_ctrl::FLASH_MMU_MEM_LP_CTRL_SPEC>;
#[doc = "configure rmemory power in lp system register"]
pub mod flash_mmu_mem_lp_ctrl;
#[doc = "configure rmemory power in lp system register\n\nRead-write, reset value `0`. Fields: [`R`](psram_mmu_mem_lp_ctrl::R), [`W`](psram_mmu_mem_lp_ctrl::W)."]
pub type PSRAM_MMU_MEM_LP_CTRL = crate::Reg<psram_mmu_mem_lp_ctrl::PSRAM_MMU_MEM_LP_CTRL_SPEC>;
#[doc = "configure rmemory power in lp system register"]
pub mod psram_mmu_mem_lp_ctrl;
#[doc = "spram mem aux ctrl , control TOP/CNNT/MODEM power domain\n\nRead-write, reset value `0x2070`. Fields: [`R`](spram_mem_aux_ctrl::R), [`W`](spram_mem_aux_ctrl::W)."]
pub type SPRAM_MEM_AUX_CTRL = crate::Reg<spram_mem_aux_ctrl::SPRAM_MEM_AUX_CTRL_SPEC>;
#[doc = "spram mem aux ctrl , control TOP/CNNT/MODEM power domain"]
pub mod spram_mem_aux_ctrl;
#[doc = "sprf mem aux ctrl , control TOP/CNNT power domain\n\nRead-write, reset value `0x2070`. Fields: [`R`](sprf_mem_aux_ctrl::R), [`W`](sprf_mem_aux_ctrl::W)."]
pub type SPRF_MEM_AUX_CTRL = crate::Reg<sprf_mem_aux_ctrl::SPRF_MEM_AUX_CTRL_SPEC>;
#[doc = "sprf mem aux ctrl , control TOP/CNNT power domain"]
pub mod sprf_mem_aux_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](sdprf_mem_aux_ctrl::R), [`W`](sdprf_mem_aux_ctrl::W)."]
pub type SDPRF_MEM_AUX_CTRL = crate::Reg<sdprf_mem_aux_ctrl::SDPRF_MEM_AUX_CTRL_SPEC>;
#[doc = "need_des"]
pub mod sdprf_mem_aux_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x70`. Fields: [`R`](cpu_sprom_mem_aux_ctrl::R), [`W`](cpu_sprom_mem_aux_ctrl::W)."]
pub type CPU_SPROM_MEM_AUX_CTRL = crate::Reg<cpu_sprom_mem_aux_ctrl::CPU_SPROM_MEM_AUX_CTRL_SPEC>;
#[doc = "need_des"]
pub mod cpu_sprom_mem_aux_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x2070`. Fields: [`R`](cpu_sprf_mem_aux_ctrl::R), [`W`](cpu_sprf_mem_aux_ctrl::W)."]
pub type CPU_SPRF_MEM_AUX_CTRL = crate::Reg<cpu_sprf_mem_aux_ctrl::CPU_SPRF_MEM_AUX_CTRL_SPEC>;
#[doc = "need_des"]
pub mod cpu_sprf_mem_aux_ctrl;
#[doc = "intr hp2lp configuration register 0\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](intr_hp2lp_conf_0::R), [`W`](intr_hp2lp_conf_0::W)."]
pub type INTR_HP2LP_CONF_0 = crate::Reg<intr_hp2lp_conf_0::INTR_HP2LP_CONF_0_SPEC>;
#[doc = "intr hp2lp configuration register 0"]
pub mod intr_hp2lp_conf_0;
#[doc = "intr hp2lp configuration register 1\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](intr_hp2lp_conf_1::R), [`W`](intr_hp2lp_conf_1::W)."]
pub type INTR_HP2LP_CONF_1 = crate::Reg<intr_hp2lp_conf_1::INTR_HP2LP_CONF_1_SPEC>;
#[doc = "intr hp2lp configuration register 1"]
pub mod intr_hp2lp_conf_1;
#[doc = "intr hp2lp configuration register 2\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](intr_hp2lp_conf_2::R), [`W`](intr_hp2lp_conf_2::W)."]
pub type INTR_HP2LP_CONF_2 = crate::Reg<intr_hp2lp_conf_2::INTR_HP2LP_CONF_2_SPEC>;
#[doc = "intr hp2lp configuration register 2"]
pub mod intr_hp2lp_conf_2;
#[doc = "intr hp2lp configuration register 3\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](intr_hp2lp_conf_3::R), [`W`](intr_hp2lp_conf_3::W)."]
pub type INTR_HP2LP_CONF_3 = crate::Reg<intr_hp2lp_conf_3::INTR_HP2LP_CONF_3_SPEC>;
#[doc = "intr hp2lp configuration register 3"]
pub mod intr_hp2lp_conf_3;
#[doc = "intr hp2lp configuration register 4\n\nRead-write, reset value `0xff`. Fields: [`R`](intr_hp2lp_conf_4::R), [`W`](intr_hp2lp_conf_4::W)."]
pub type INTR_HP2LP_CONF_4 = crate::Reg<intr_hp2lp_conf_4::INTR_HP2LP_CONF_4_SPEC>;
#[doc = "intr hp2lp configuration register 4"]
pub mod intr_hp2lp_conf_4;
#[doc = "intr hp2lp status register 0\n\nRead-only, reset value `0`. Fields: [`R`](intr_hp2lp_status_0::R)."]
pub type INTR_HP2LP_STATUS_0 = crate::Reg<intr_hp2lp_status_0::INTR_HP2LP_STATUS_0_SPEC>;
#[doc = "intr hp2lp status register 0"]
pub mod intr_hp2lp_status_0;
#[doc = "intr hp2lp status register 1\n\nRead-only, reset value `0`. Fields: [`R`](intr_hp2lp_status_1::R)."]
pub type INTR_HP2LP_STATUS_1 = crate::Reg<intr_hp2lp_status_1::INTR_HP2LP_STATUS_1_SPEC>;
#[doc = "intr hp2lp status register 1"]
pub mod intr_hp2lp_status_1;
#[doc = "intr hp2lp status register 2\n\nRead-only, reset value `0`. Fields: [`R`](intr_hp2lp_status_2::R)."]
pub type INTR_HP2LP_STATUS_2 = crate::Reg<intr_hp2lp_status_2::INTR_HP2LP_STATUS_2_SPEC>;
#[doc = "intr hp2lp status register 2"]
pub mod intr_hp2lp_status_2;
#[doc = "intr hp2lp status register 3\n\nRead-only, reset value `0`. Fields: [`R`](intr_hp2lp_status_3::R)."]
pub type INTR_HP2LP_STATUS_3 = crate::Reg<intr_hp2lp_status_3::INTR_HP2LP_STATUS_3_SPEC>;
#[doc = "intr hp2lp status register 3"]
pub mod intr_hp2lp_status_3;
#[doc = "intr hp2lp status register 4\n\nRead-only, reset value `0`. Fields: [`R`](intr_hp2lp_status_4::R)."]
pub type INTR_HP2LP_STATUS_4 = crate::Reg<intr_hp2lp_status_4::INTR_HP2LP_STATUS_4_SPEC>;
#[doc = "intr hp2lp status register 4"]
pub mod intr_hp2lp_status_4;
#[doc = "spram mem aux ctrl , control CPU power domain\n\nRead-write, reset value `0x2070`. Fields: [`R`](cpu_spram_mem_aux_ctrl::R), [`W`](cpu_spram_mem_aux_ctrl::W)."]
pub type CPU_SPRAM_MEM_AUX_CTRL = crate::Reg<cpu_spram_mem_aux_ctrl::CPU_SPRAM_MEM_AUX_CTRL_SPEC>;
#[doc = "spram mem aux ctrl , control CPU power domain"]
pub mod cpu_spram_mem_aux_ctrl;
#[doc = "bus clock gating bypass configuration register\n\nRead-write, reset value `0x1f`. Fields: [`R`](bus_clock_gate_bypass::R), [`W`](bus_clock_gate_bypass::W)."]
pub type BUS_CLOCK_GATE_BYPASS = crate::Reg<bus_clock_gate_bypass::BUS_CLOCK_GATE_BYPASS_SPEC>;
#[doc = "bus clock gating bypass configuration register"]
pub mod bus_clock_gate_bypass;
#[doc = "bus clock gating bypass configuration register\n\nRead-write, reset value `0x08`. Fields: [`R`](rst_event_bypass::R), [`W`](rst_event_bypass::W)."]
pub type RST_EVENT_BYPASS = crate::Reg<rst_event_bypass::RST_EVENT_BYPASS_SPEC>;
#[doc = "bus clock gating bypass configuration register"]
pub mod rst_event_bypass;
#[doc = "usb_otghs Control configuration register\n\nRead-write, reset value `0x0104`. Fields: [`R`](usb_otghs_ctrl::R), [`W`](usb_otghs_ctrl::W)."]
pub type USB_OTGHS_CTRL = crate::Reg<usb_otghs_ctrl::USB_OTGHS_CTRL_SPEC>;
#[doc = "usb_otghs Control configuration register"]
pub mod usb_otghs_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x0250_9110`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "need_des"]
pub mod date;
