/*
 * Copyright (c) 2026 openEuler Community.
 * PilotGo-plugin-a-tune licensed under the Mulan Permissive Software License, Version 2.
 * See LICENSE file for more details.
 */

package service

import (
	"reflect"
	"testing"
)

func TestExtractKeyValue(t *testing.T) {
	cases := []struct {
		name  string
		input string
		want  map[string]string
	}{
		{
			name:  "dotted sysctl parameter names keep their prefixes",
			input: "vm.drop_caches=3,net.ipv4.tcp_tw_reuse=0,kernel.numa_balancing=0,ulimit.nofile=7119",
			want: map[string]string{
				"vm.drop_caches":        "3",
				"net.ipv4.tcp_tw_reuse": "0",
				"kernel.numa_balancing": "0",
				"ulimit.nofile":         "7119",
			},
		},
		{
			name:  "values may contain spaces, negative numbers and booleans",
			input: "net.ipv4.ip_local_port_range=8192 65535,connector.enableLookups=false,net.ipv4.tcp_fin_timeout=-1",
			want: map[string]string{
				"net.ipv4.ip_local_port_range": "8192 65535",
				"connector.enableLookups":      "false",
				"net.ipv4.tcp_fin_timeout":     "-1",
			},
		},
		{
			name:  "evaluation values keep their existing parse",
			input: "duration=48.58,throughput=39149753.00",
			want: map[string]string{
				"duration":   "48.58",
				"throughput": "39149753.00",
			},
		},
	}

	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			if got := extractKeyValue(tc.input); !reflect.DeepEqual(got, tc.want) {
				t.Fatalf("extractKeyValue(%q) = %#v, want %#v", tc.input, got, tc.want)
			}
		})
	}
}
